# spec-0150: The bot performs what a play states — each step made as the input a player's client sends, on the delve as it ships, by one performer that knows no verb; a verb's step is a sequence in the same alphabet, written by the compiler that knows the verb's play; and the bot's verdict is the last rung before a release, never a premise of the build or of a trial

- **Status**: Proposed
- **Depends on**: ADR-0041 (Draft), whose seventh step this is; spec-0147, whose play, alphabet and exported `play` step it performs and whose whole-play grant it removes; spec-0149, whose trial it stands beside and whose ledger the staging gate reads with the bot's report; spec-0135, spec-0141 and spec-0145, whose ride, party run and `when` step it re-states as inputs. Both are on `main`, and this spec is read against them as they landed.
- **Ground**: written against `main` at `cf5732aad` (`critical-path.json` format 20), read for: `harness/src/critical-path.ts` (the 16 step kinds of the wire, a number to verify), `harness/src/sequencer.ts` (`dispatch`, `StepExecutor`), `harness/src/executor.ts` and the 41 files of `harness/src/executor/` (a number to verify), `harness/src/crosshair.ts`, `harness/src/held-item.ts`, `harness/src/waypoints.ts`, `harness/src/party.ts`, `harness/src/party-live.ts`, `harness/src/report.ts`, `harness/package-lock.json`, `crates/delvec/src/compiler/plan/path/mod.rs` (`Step`, 13 variants, a number to verify; `CRITICAL_PATH_FORMAT_VERSION`), `crates/delvec/src/compiler/nav/route/mod.rs` (`positions_of`, `walked_positions_of`), `crates/delvec/src/compiler/waypoints.rs`, `.github/workflows/ci.yml` (the two bot jobs); against the plays branch at `80b036bd8` for spec-0147, `harness/src/critical-path.ts` (format 21, the `play` step, `PLAY_INPUTS`), `harness/src/play.ts`, `harness/src/executor/play.ts`, `harness/src/report.ts`, `harness/test/fixtures/critical-path-format-21-built.json` and `docs/reference/authored-content.md` (the records of the pinned inputs, of the field values and of what a click reaches); against the trials branch at `ba9123e1d` for spec-0149; and corrected against `main` at `2fec945f6` (`dsl 0.92.0`, `critical-path.json` format 21), where both landed, read for: `harness/src/sequencer.ts` (`dispatch`: 17 arms), `harness/src/executor/` (42 files, 16 of them holding the 17 step methods, `talk.ts` two), `harness/src/play.ts`, `harness/src/executor/play.ts`, `harness/src/executor/when.ts`, `harness/src/report.ts`, `harness/src/run.ts`, `crates/delvec/src/compiler/plan/path/mod.rs` (`Step`, 13 variants; `Exported::Play`), `crates/delvec/src/compiler/play/record.rs` (`step_json`, `fill`), `crates/delvec/src/compiler/plan/path/establish.rs` (`Granted`), `crates/delvec/src/compiler/trial/pack.rs`, `crates/dsl/src/play.rs` (`DW1160`'s arms), `tools/creator/staging-gate.py` (`premise_state`, `premise_states`, `proof_refusals`, `--run-report`, `--branch-runs`, `--campaign`), the records of `docs/reference/authored-content.md` and spec-0147 and spec-0149 as landed; the pinned bot library and the pinned server jar at the sites `docs/reference/player-inputs.md` names; ADR-0041 §4.6, §4.7, §4.9, §4.10, §6 and §8; and corrected again against the world-writes branch (spec-0148) at `b430fd8cc` (`dsl 0.93.0`, `critical-path.json` format 22, the death plan at format 7), merged under round 3, read for: `crates/delvec/src/compiler/plan/path/mod.rs` (`Step::When`'s `sets`, `EntrySet`), `crates/delvec/src/compiler/entry.rs` (`owed`, a row owed only when its cell does not hold its value), `crates/delvec/src/compiler/emit/manifest.rs` (the `when` step's `sets` rows, a shot row's `aim`), `crates/delvec/src/compiler/deathplan.rs` (`DEATH_PLAN_FORMAT_VERSION` 7, `dealt_by`), `harness/src/critical-path.ts` (`EntrySet`, `ENTRY_INPUTS`), `harness/src/executor/when.ts` (`entryOrder`, `setEntry`), `harness/src/shot.ts` (`shotAimThrough`), `harness/src/executor/` (44 files: the 42 above and rounds 1 and 2's `perform.ts` and `aboard.ts`), `harness/src/sequencer.ts` (`dispatch`: 17 arms).
- **What it is for**: a campaign says a blow with its own blade finishes a task. The build proves the party can get there holding the blade; the trial has a test body land the blow by a function of the server. Before a release one thing is still untested: a player's client, on the server the delve ships with, walking there and clicking. After this spec the bot does that for every play on every path it walks, says for each step whether the game took the input, and says for each play whether what it states then held. It does the same for the engine's own verbs, by the same code.
- **Research**: what the pinned bot library sends and what the pinned server does with each packet are read, and landed in `docs/reference/player-inputs.md`. Every rule states whether it is **[read]** (with the site), **[authored]** (a decision of this spec) or **[unsupported]** (§13 lists each with the round that owes its reading).
- **Numbers**: spec `0150`; `critical-path.json` format `23`; `DW1179`, one used (§11). `dsl_version` `0.94.0` is returned unused: the documents gain no surface. `DW1180`, `DW1181` and `DW1182` are returned unused.
- **Non-goals**: any change to what `delvec build` proves of a play's outcome, or to what a trial is; the bot as the instrument of a trial (§12); a play made by more than one body (ADR-0041 §6 F6); a new input in the alphabet; the release comparison of the whole world against the model (ADR-0041 §4.9), which reads frames and dated writes and is owed after step 6; any model in the harness of what the game does with an input.

## 1. What performing is **[authored, under ADR-0041 §4.6]**

To **perform** a step is to make the input it names the way a player's client makes it: the body walks to the stance, turns to the target, holds what the step says and sends the packet. Nothing is applied by command, and nothing in the harness says what the input is for.

- **One performer.** One module makes every input of the alphabet, for a play and for a verb alike. It knows the thirteen kinds and no step kind of the path, no objective and no trigger.
- **The harness holds no game code.** It sends the one packet a kind names, with the fields the step states. What the pinned client would add by running the game on its own side is not sent (§12).
- **A step ends in one of five words.** *Performed*: the input was made and a reading taken on the server shows the game's state took it. *Received*: the input was made and the server acknowledged handling the packet; nothing readable says what it did with it. *Sent*: the input was made and the pinned protocol gives a client nothing to read back. *Granted*: the step says `granted`, the input was not made and its result was applied by command. *Failed*: the input could not be made as the build proved it, or its reading did not hold.
- **The outcome is the play's own.** Whether content answered an input is never judged at the input. It is judged once, after the last step, from the terms the path exports (§4).
- **The bot's verdict reaches nothing upstream.** `delvec build` and `delvec trial` read no run report. A premise is tried by its trial alone (spec-0149 §9), and a claim is proven by the build alone.

## 2. Each of the thirteen kinds, as the bot makes it

**[read: `docs/reference/player-inputs.md` §1 to §3, for every library call, packet and handler below; the choice among them authored.]** Where a library call writes exactly the packet the step states, the performer calls it. Where the call fixes a field the step states, hides one the performer must read back, or does not exist, the performer writes the packet through `bot._client.write` with every field stated. One function writes each packet.

| `do` | Before the input | The input | Read after | Ends as |
|---|---|---|---|---|
| `go`, on foot | none | the harness's walker over the leg the build proved (`walkTo` over `bot.pathfinder`), crouched while a `sneak` is held | the server holds the body in the `stand` cell | performed |
| `go`, aboard | the server seats the body on the vehicle | the ride's drive along `medium` at `rate`: `vehicle_move`, one a server tick, as the `ride` step drives today, and no `player_input`; a cart is waited for on its rails | the server seats the body on the vehicle at the last medium cell | performed |
| `look` | none | `bot.lookAt(aim, true)`, then one game tick of the server's clock | the server's rotation of the body points at `aim` within one degree | performed |
| `hold` | the stack the step's `match` names is found by asking the server slot by slot | `bot.equip(stack, "hand")`: `held_item_slot` for a hotbar stack, clicks on the player's own inventory for any other, which the row records | `match` holds of the main hand, asked of the server | performed |
| `use-item` | the hand as `hold` leaves it; the body turned to `facing` where the step has one | `use_item {hand: 0, sequence, rotation}`, written by the performer; with `for`, `block_dig {status: 5}` once `for` game ticks have passed on the server's clock | the acknowledgement of `sequence` | received |
| `use-block` | the stance reached; the hand set (`with`, or an empty hotbar slot selected); the body turned to `aim`; the client's own pick from the eye meets `face` of the target cell first | `block_place {hand: 0, location, direction, cursor, insideBlock: false, worldBorderHit: false, sequence}`, written by the performer, the cursor `aim` less the cell | the acknowledgement of `sequence` | received |
| `use-body` | the stance, the hand and the turn as `use-block`; the body found (§2.1); the pick meets that body first | `use_entity {target, mouse: 0, hand: 0, sneaking}`, written by the performer, `sneaking` the sneak the play holds | nothing | sent |
| `strike-body` | as `use-body` | `bot.attack(entity)`: `use_entity {mouse: 1, sneaking}` and the swing | nothing | sent |
| `mount` | as `use-body`, on the vehicle's body; no sneak held (§2.2) | as `use-body` | the server seats the body on that vehicle | performed |
| `dismount` | the server seats the body | `player_input {shift: true}`, eight game ticks, `player_input {shift: false}`, written by the performer | the server seats the body on nothing, and has placed it | performed |
| `sneak`, on foot | none | `bot.setControlState("sneak", held)` | the body's sneaking flag on the server equals `held` (U2) | performed |
| `sneak` held, aboard | | **not made**: refused by name (§2.2) | | failed |
| `jump`, on foot | the body is on the ground | `bot.setControlState("jump", true)` for one game tick of the server's clock, then `false` | nothing | sent |
| `jump`, aboard | | **not made**: refused by name (§2.2) | | failed |
| `drop` | the hand as `hold` leaves it; turned to `facing` where the step has one | `block_dig {status: 4}`, or `{status: 3}` with `all`, written by the performer | the count of the main hand's stack on the server fell by one, or to nothing with `all` | performed |
| `wait` | none | none | `for` game ticks have passed on the server's clock | performed |
| a granted `go` | none | `tp` of the body to the centre of `stand`, the vehicle when aboard | the command was not refused | granted |
| a granted act | none | `give` of `yields.give` | the command was not refused | granted |

- **Why the performer writes five packets itself.** `bot.activateItem` keeps its `sequence` private, `bot.activateBlock` writes `sequence: 0`, looks at the block's centre and always swings, `bot.activateEntity` writes `sneaking: false`, which stands a sneaking body up, `bot.mount` and `bot.useOn` write no `hand`, `bot.dismount` writes `jump`, and nothing in the library drops from the hand without a window click. Each is read; each would make the input other than the one the step states.
- **An empty hand is a selected empty hotbar slot.** `bot.unequip("hand")` can throw the held stack away. A body with no empty hotbar slot first moves the stack of its last hotbar slot into an empty slot of its own inventory by clicks on that inventory (`bot.moveSlotItem`, the `window_click` the library's own empty hand makes), recorded `by: inventory`, and selects that slot; a body whose inventory has no empty slot either fails the step by name. A hand is never emptied by a drop. The hotbar slot a `perform` step found selected is selected again after the step: an empty slot left selected would take the next stack the body picks up into the main hand, a state no step after it states. *(Corrected in round 4: the live gallery's class kit fills all nine hotbar slots, and a verb's blow with no `with` failed there by name; a player empties a hand the same way.)*
- **A blow lands with the strength the hand has when it is struck**, as in a trial (spec-0149 §4). A `wait` before it is the author's.
- **A step made from a seat** carries `aboard`, makes no leg of its own, and takes its pick from the rider's eye, with every look forced, as an act after a ride that stays is made today.
- **Every wait is on the server's clock.** The performer waits for a turn, a hand, a sneak, a jump and a drop to be taken by game ticks of the server's clock (`executor/clock.ts`), never by the client's physics ticks, which the host's wall clock drives (`harness/test/hatch-stand.test.ts` holds every harness source to it). A jump held for one game tick spans one or two of the client's physics ticks; the body leaves the ground on the first, so it is one jump (U5).
- **The sneak is the performer's.** It holds the sneak state across the steps of one play, gives it to the walker for each leg and restores it after every call that writes `player_input` without `shift`. Aboard no sneak is held (§2.2).
- **A cutscene, a death and a forced move** during a step are met by the machinery that meets them today (`executor/cutscene.ts`, `executor/death.ts`, `executor/transport.ts`); the performer adds none.

### 2.1 Finding a body, and the pick **[authored; the readings read]**

A client reads no tag, so a selector names nothing to it. The performer takes every tracked entity of the exported `kind` whose feet are within four blocks of the exported `at`, asks the server of each, by its UUID, whether the exported selector matches it (`askBody`, which the staging of a fight already uses), and takes the match nearest the stance. No match fails the step as *target*.

The pick is the client's own and already exists (`harness/src/crosshair.ts`): a ray from the body's eye along its look, clipped by block outlines, kept on an entity only when the entity is strictly nearer, to 4.5 blocks for a block and 3.0 for an entity **[read: *Record: what a click reaches*, `docs/reference/authored-content.md`]**. The performer casts it after the turn and requires the first thing met to be the step's target: the body found above, or `face` of the target cell. Anything else fails the step as *pick*, naming what the ray met. The module gains the face a block hit lands on; it gains no rule.

The build proved the same click with no server (`compiler::click`, spec-0147 §5.3). The bot's pick is not a second proof of it: it is the reading of whether the world the server built, with the body where the walk really left it, is the world the proof read.

### 2.2 What the performer does not make **[read]**

- **A blow on a block is no kind.** A delve's player is in adventure mode, and the pinned server returns from a strike before `BlockBehaviour.attack` unless the main hand's stack carries a `can_break` that admits the block (`ServerPlayerGameMode.handleBlockBreakAction`, `Player.blockActionRestricted`; *Record: a blow on a block*, `docs/reference/authored-content.md`). Spec-0147 left it out of the alphabet (its §2.3), and a document that states `strike-block` is refused by the parser (`DW0100`). The exported path cannot carry one, and the harness refuses it as it refuses every `do` it does not know.
- **A mount's jump.** It is `entity_action` with `start_horse_jump` and a `jumpBoost`, not a flag of `player_input`; the library has no call for it and the boost the pinned client sends is unread (U4). A play cannot hold one performed (spec-0149, `DW1164`), and no verb makes one, so nothing would run the code. It is built with whatever first exports one.
- **A sneak in the saddle.** The pinned server unseats a rider whose sneak state is set, one tick after it is set (*Record: what a trial's test body can do*, U4, `docs/reference/authored-content.md`), and `player_input` with `shift` sets it (`handlePlayerInput`, `docs/reference/player-inputs.md` §2). So a `sneak` with `held: true` made aboard, and a `mount` made while a sneak the play holds is set, are a dismount in the pinned game, and every step the build proved aboard after them would be made from a seat the body has left. A play states neither as a dismount, and `DW1160` refuses neither today (§14). The performer refuses both by name, as *refused*, before any packet is sent: it never makes an input whose effect in the pinned game is another kind than the step names.
- The harness refuses each by name, as it refuses a step kind it does not know. A path that reaches the bot holds no mount's jump while `DW1164` stands; the refusal is what says so if one ever does, and what says so of a sneak in the saddle until spec-0147 refuses it where it is written.

## 3. What the exported step carries **[authored]**

`critical-path.json` and each `validation/world-path-*.json` move from format 22 to format 23, once. The `play` step of format 22 becomes the `perform` step, and six step kinds of the path, with one form of a seventh, become `perform` steps too (§5).

```
{ "action": "perform",
  "of": { "play": "play/<id>", "premise": "<sha256>", "for": { "objective": … } | { "trigger": … } }
      | { "verb": "reach" | "interact" | "trigger" | "expire" | "when" | "ride" | "collect", "id": "<what it performs>" },
  "given": [ term, … ],
  "steps": [ input, … ],
  "passes": [ oracle, … ],
  "tries": n,
  "pursuers": [ … ] }
```

beside the keys every positioned step carries today where they apply (`census`, `cutscene_seconds`, `en_route_cutscene_seconds`, `race_wait_ticks`, `keep_out`, `transport` as the landing of a carry). `given` is empty for a verb. `tries` is 1 but where the step's last input is a shot's `use-item` (§5): a `shot` trigger, or a `when` whose last row a shot sets. While the oracle has not passed, the harness makes that `look` and that `use-item` again, up to `tries` makings in all; no other input is made twice.

**An input** is the record of spec-0147 §9, as format 22 carries it, with what a performer needs added:

| Key | On | What it is | Written from |
|---|---|---|---|
| `aim` | `look`, and every act with a target | the point the click meets, a world point | `compiler::click::meets`, from the stance's eye |
| `face` | an act on a block | the face of the target cell that `aim` lies on, one of the six: a face the use takes effect on (`blockshape::press_faces`, read from the pinned jar), `aim` on the block's own outline *(corrected in round 5 of the live walk: a floor bell aimed at its top is received and never rings)* | the same answer |
| `crosses` | an act on a block or a body | each cell, other than a block target's own, that the line from the stance's eye to `aim` passes within a tenth of a block of and that holds a block whose outline is not its whole cell, with that outline: what the bot's pick meets there, which the bot library's collision shapes are not for a block with no collision (a rail under a cart) *(added in the same round; the engine's own click question still models such a cell as clear, a debt)* | the assembled blocks, `blockshape::outline` |
| `landing` | a `go` | `true` on a carry's landing (a `ride` that leaves: the `go` after its `dismount`), which has no walked leg into it; absent on every other `go`, a play's after its own `dismount` included, which walks the leg its proof judged *(added in the same round: the harness inferred a landing from the input before it)* | the `ride` row of §5 |
| `target.outline` | a `use-block` | the boxes of the target block's outline, world points: what the bot's pick meets at the target cell, which the bot library's collision shapes are not for a block with no collision (a button, a lever) *(added in the same round)* | `blockshape::outline` |
| `facing` | `use-item`, `drop` | the `aim` of the nearest earlier step of the same `perform` that has one; absent when none has | the steps before it |
| `target.kind`, `target.at`, `target.box` | a body target, beside its selector | the entity type, the feet and the box of the body where the story stands it when the step is made | `compiler::presence`, the place a `talk-to` step already exports a body at |
| `match` | every step that names an `item` | the item predicate the step states: the bare item id. A play's step and a verb's requirement name an item, never a stack, and any stack of it is what the build's supply proof and the engine's own test of the hand admit; a predicate with a supply's components would be narrower than what the step states (§8.6 names two stacks it cannot tell apart) | the step's `item`, namespaced |
| `yields.give` | a step that yields | the stack as `give` takes it, every component included | the same formatter |
| `medium`, `rate` | a `go` made aboard | the medium cells, the start first, and the blocks a second | what the `ride` step carries today |
| `vehicle_kind`, `body` | `mount` | boat, minecart or mount, and the cells the vehicle's body stands in | the same |

- **Every stance is a walked position of the path.** A `stand` that differs from the position before it — a play's, a collapsed verb's, and the stance a `when` step's row is made from (spec-0148 §7.2) — is the destination of a leg of `validation/critical-path-waypoints.json` (and of each world's), in path order, with the climbs, jumps, doors and water the route proof found: a collapsed verb's stance is the end of the route proof's leg into its step (`nav::route::walked_positions_of`); a play's legs are the legs its proof judges (spec-0147 §5.2), each routed by the route proof's own router; and a `when` row's stance splits the leg into its step, each part routed the same way (`nav::exported_legs`, which refuses a part no route walks as `DW0311`). A stance reached by a carry — a ride's leaving cell, a landing — is a position of the path with no walked leg into it, and a step made from a seat has no stance. The bot never walks a leg the build did not hand it. Spec-0147 §5.2 kept a play's legs out of the waypoint export; this spec puts them in, and its `transport` goes: the step after a play is walked to from the play's last stance, by that step's own leg, which is the leg spec-0147 judges as the leg out.
- **A leg is proven in the state the bot walks it.** A `go` between a `sneak` held and its release is proven and exported as a sneak leg, by the proof a crouched leg of the path has today (spec-0132 §5.2, its `stand_ups`); a `go` aboard as spec-0135 proves a ridden leg. A leg the body cannot make in that state is the route family's code, naming the step.
- **A body is where the story has it.** Spec-0147 §5.3 proves an act on a body at the body's mark and names the story's moves as a debt. A performer walks to the body, so the debt is paid here: the stance, the click and `target.at` are taken at the place the story stands the body in the state the step is made in, and a body the story has not stood there is `DW1162`.
- **The `then` is a term.** A play's `passes` is one oracle, `{ "holds": [ term ], "within": ticks }`, the term the scoreboard term of the score the engine keeps the condition by (spec-0145 §3), on the party's holder or, for a `player` condition, on the performing member.
- **`grant` and `transport` are not exported.** A harness that cannot grant a play whole has no second way to pass one.
- A harness handed a format it does not know, an input it does not know, or an input without a key its kind takes, refuses the path before it connects.
- **The death plan does not move.** It stays at format 7: every collapsed step is re-stated as one `perform` step at its own index, and the play's step keeps the slot it has, so every exported index the death plan and the combat plan name is unchanged.

### 3.1 What a step passes on

An oracle is a reading the harness already takes, written as data:

| Oracle | Passes when |
|---|---|
| `{ "complete": "obj/<id>" }` | the objective's anchored completion marker has arrived |
| `{ "expired": "obj/<id>", "within": ticks }` | the objective's expiry marker arrives in the window; its completion marker arriving first fails the step |
| `{ "fired": "trigger/<id>" }` | a marker of the trigger arrives that had not arrived when the step's first input was made |
| `{ "holds": [ term, … ], "within": ticks }` | every term reads true on the server in the window after the last input |

A `perform` step with no oracle passes when none of its inputs failed. A step's `census` is performed where it is today: in front of the first input that is not a `go`, a `look`, a `hold` or a `sneak`, or in front of the wait when there is none; a census of riders is read after the last input.

The window of `holds` is counted on the server's clock from a reading taken as the last input is sent. The bot reads a term once a round trip, not once a tick, so it passes on the first reading that is true and fails only when a reading taken after `within` plus 20 game ticks is still false; the row states the tick of the first true reading. Whether a window is long enough is the designer's (ADR-0041 §1), and the trial is what holds a play to `within` exactly.

A stated or a read `yields` of a performed step is read as the count of that item on the body, asked of the server before the step and in the window after it (U3): it rose, or the step is *failed* as a yield.

## 4. A play under the bot

At a `perform` step of a play the harness, in order:

1. asks every `given` term. One that does not hold fails the play as *given*: the build proved it holds there.
2. takes the marker count of what the play is `for`, so the `when` step after it is owed exactly the arrivals the play brings.
3. makes each step (§2). A failed step ends the play there; the steps after it are recorded as not made.
4. awaits `passes`.
5. records the play as **performed** when every step ended performed, received, sent or granted and the outcome held; as **failed** otherwise.

No step is skipped, retried or replaced by a command. The `when` step that follows is itself a `perform` step (§5) and passes on the objective's or the trigger's own marker, so what the play is for is confirmed by the engine's own completion, never by the play's verdict.

## 5. The collapse **[authored, under ADR-0041 §4.7]**

A verb is a play the engine already knows. So the compiler, which knows the verb, writes the verb's step as inputs, and the bot performs them with the one performer. The rule that decides it is exact:

> A step kind of the path becomes a `perform` step when every input its executor makes is an input of the alphabet **and** what it passes on is an oracle of §3.1. Otherwise it stays, and the reason is the input or the reading that falls outside.

Asked of every step kind the wire holds with spec-0147 landed (17, the 16 of the ground and `play`; measured at `2fec945f6` as the 17 arms of `dispatch` in `harness/src/sequencer.ts`, and again at `b430fd8cc`, where spec-0148 adds the `when` step's `sets` rows and no kind):

| Step kind | Verdict | Its inputs, or the reason it stays |
|---|---|---|
| `play` | **collapses** | its own steps; `holds` |
| `reach` | **collapses** | `go` into the completion volume; no input when the objective completes on a landing; `complete` |
| `interact` | **collapses** | on a block pressed on its own: `go`, `use-block` with the required item. On a block the engine boxes: `go`, `use-body` on its click box. Over an area: `go`, `use-body` on the tile the stance clicks. `complete` |
| `trigger` | **collapses** | `strike` and `use` on the trigger's box: `go`, `strike-body` or `use-body`; `use` on a block: `go`, `use-block`; `approach` and `step`: `go`; `strike-npc` and `strike-assembly`: `go`, `strike-body`; `shot`: `go`, `hold` the bow, `look` along the arc, `use-item` held for the draw, with `tries`; `use-item`: `go`, `use-item` held. `fired` |
| `expire` | **collapses** | `go`, or nothing from a seat; `expired` |
| `when` | **collapses** | for each block its condition sets (spec-0148 §7.2) and whose cell does not already hold the value: a `use`, `go` to the row's stance and `use-block` on the cell; a `shot`, `go` to the row's stance, `hold` the bow, `look` along the arc through the row's aim and `use-item` held for the draw, with `tries`; a `touch` is the `go` into the place and makes no input of its own. Then `go` where the condition has a place, `hold` where it reads the hand, and a value that lapses made last, from the place's stance where the step has one. `complete` or `fired` |
| `ride` | **collapses** | `go` to the boarding cell, `hold` the steering item where the kind needs one, `mount`, `go` aboard, and for a ride that leaves, `dismount` and `go` to the leaving cell the vehicle proof chose (spec-0135). That last `go` is a carry's landing, a position of the path with no walked leg into it: the dismount sets the body down beside the seat and the walker steps it onto the cell; the leg on from it is walked. No oracle |
| `collect` | **stays, but for one form** | gathered by a use on a body the engine stands — an actor at its mark that wears the answer box the collect's window opens (`bodies::owed_uses`): `go`, `use-body` with the tool, its `yields` read, one of the item (every use of `bodies::BODY_USES` hands one stack of one); `complete`. A use on a body the campaign does not stand (a wild or a spawned animal) stays: §3's `target.at` cannot be written of a body nothing places, and `collect.ts` keeps that use alone. From a container the act is a click on a screen; a drop is found only after a fight; a frame and a stand take `use_entity` at a point. None is in the alphabet |
| `select-class` | **stays** | a dialog's button: words |
| `talk-to` | **stays** | a dialog's button: words |
| `choose` | **stays** | a dialog's button: words |
| `rest` | **stays** | a click, then a dialog's button: words |
| `kill` | **stays** | a fight is no sequence the compiler can write: it is steered by where bodies are |
| `witness-strike` | **stays** | it passes on the bot's own health in a window, a reading no oracle is |
| `loop` | **stays** | it passes on a forced move of exactly the loop's offset, a reading no oracle is |
| `mock` | **stays** | it is a grant: an engine act applied by its own function, with no input |
| `assert-complete` | **stays** | the frame's last assertion, with no input |

Seven collapse whole, ten stay, and one of the ten gives up one form: 17. The wire holds 11 kinds after this spec.

- **A kind that stays makes its inputs with the performer.** The walk of a `talk-to`, the click of a `rest`, the stand of a `witness-strike` and the crossing of a `loop` call the same functions a `go`, a `use-body` and a `use-block` call. No executor keeps a click of its own.
- **A `when` step's rows are inputs.** Spec-0148 §7.2 has the bot set each block a condition reads by a use, a shot or a touch, and the alphabet (spec-0147 §2.1) holds each: a use on a block is `use-block`, a shot is `hold`, `look` and a held `use-item`, and a touch is a body standing in a cell, a `go`. So by the rule above the rows collapse with the step, and the row's block-state reading (`setEntry`) goes with them: what the condition is for is passed on the engine's own marker, as every collapsed verb is.
- **What the collapse removes.** `harness/src/executor/` holds 42 files with spec-0147 landed (the 41 of the ground and `play.ts`; measured at `2fec945f6`), and 44 with rounds 1 and 2 (`perform.ts`, `aboard.ts`; measured at `b430fd8cc` merged). Sixteen execute a step kind (measured: the 17 methods `dispatch` calls live in 16 files, `talk.ts` holding `talkTo` and `choose`); the other 26 are the bot's body and channel, a leg's special moves, and the stages and observers of the ladder, and are not touched. Of the sixteen, `interact.ts`, `expire.ts`, `when.ts`, `ride.ts` and `play.ts` go, their inputs in the performer; `trigger.ts` keeps the `/trigger` echo a dialog step reads and loses the firing of a trigger; `walk.ts` keeps the walker and loses the `reach` step; `collect.ts` loses its use on a body; `harness/src/shot.ts` loses its solve, `shotAimThrough` (spec-0148's) with it; `harness/src/critical-path.ts` loses `EntrySet` and `ENTRY_INPUTS`. The round that removes them states the count of files and of lines before and after.
- **What the grant's removal removes**, against the files as landed at `2fec945f6`, where the bot grants a play whole and then waits out the effect it ran: `harness/src/play.ts` whole (117 lines: the move to `transport`, the bare `give` of each `yields`, the grant as a `mock` step, the verdict, `arrivalsBaseline`); `harness/src/executor/play.ts` whole (78 lines: the grant, the `EFFECT_SETTLE_MS` wait after it, the arrivals it credits); `MineflayerExecutor`'s `grantedArrivals` and `playResults` (`harness/src/executor.ts`) and the baseline `executor/when.ts` takes from them; the run report's `recordPlays` and its `plays.granted` count (`harness/src/report.ts`) and their call in `harness/src/run.ts`; `PlayStep`'s `transport` and `grant` and the `play` arm of the parser and of `dispatch` (`harness/src/critical-path.ts`, `harness/src/sequencer.ts`); `harness/test/play.test.ts` and the two fixtures of the `play` step (`critical-path-format-22.json` and `critical-path-format-22-built.json`, the format-21 pair renamed when spec-0148 moved the format); and in the compiler, the `transport` and `grant` members `compiler/play/record.rs` writes into the exported step. The trial's establishment applies an earlier play by its own `Granted` (`compiler/plan/path/establish.rs`, built by `compiler/trial/pack.rs`), not by the exported `grant`, and keeps it: a trial pack does not move.
- **What the compiler gains.** For each collapsed kind, the stance and the click come from the one click question (`compiler::click`), which spec-0147's second round already holds every press proof to. A press whose own proof passes and for which that question finds no stance, or a click that meets something else, is the engine disagreeing with itself: `DW1179`, never a step exported for the bot to fail on. The aim of a shot is the arc `compiler::nav::shot` proves; `tries` is 20 and the draw is the ticks a full charge takes plus one, the two constants `harness/src/shot.ts` holds today, written once in the compiler.
- **A step-level `sneak` becomes two inputs.** A collapsed step that is walked crouched carries `sneak` held in front of its `go` and released after it.

**What the collapse must never do.**

1. **Move game logic into the harness.** The harness may not decide what an input is for, what a block or an item does, where a body is, which stance clicks, or whether a click would land: each is exported. It makes inputs, takes readings and compares them. The ballistics of a shot leave it with this spec.
2. **Make the bot's pass a precondition of the build's proof.** No byte `delvec build` writes, and no verdict of `delvec trial`, depends on a run report. A test holds it by building with and without a report beside the tree.
3. **Turn a derivation into a premise.** A verb written as inputs is still read with no premise and no trial. Only a `perform` step `of` a play carries a `premise`.
4. **Leave a second way to pass.** A collapsed kind has no executor of its own left to fall back to, and a play has no grant.

## 6. The report **[authored, under Vacuity]**

The run report states, zeroes included:

```
"inputs": { "steps": n, "by_kind": { "go": …, … }, "performed": …, "received": …, "sent": …, "granted": …, "failed": …, "not_made": … },
"verbs":  { "performed": n, "failed": n, "by_verb": { "reach": …, … } },
"plays":  { "on_path": n, "performed": n, "failed": n,
            "rows": [ { "play": "play/<id>", "premise": "<sha256>", "for": …, "verdict": "performed" | "failed",
                        "steps": [ { "do": …, "ends": "performed" | "received" | "sent" | "granted" | "failed" | "not-made",
                                     "reading"?: "<what was read>", "by"?: "inventory" } ],
                        "outcome": { "held": bool, "first_true_tick"?: n, "within": n, "yields": [ … ] },
                        "finding"?: { "class": …, "judges": …, "step"?: j, "says": "<one sentence>" },
                        "members"?: [ … ] } ] }
```

Every count is computed from the path's own steps: `plays.on_path` is the number of `perform` steps `of` a play on the path walked, and `performed + failed` equals it or the run is red as untraversed. The harness prints `input binding: I input(s) of P perform step(s) — k performed, r received, s sent, g granted, f failed, m not made; plays: p performed of n on the path; verbs: v performed of w` on every run. The `granted` count of a whole play, which spec-0147 §9 reports, is gone with the grant.

### 6.1 What a red performance tells the author

A failed play carries one finding, with a class that says whose it is:

| Class | When | Judges | Says, in the play's own terms |
|---|---|---|---|
| *given* | a `given` term does not hold | the compiler's output | the story is not in the state the build proved in front of this play, naming the term |
| *leg* | the walk to a stance failed | the compiler's output | the body could not get to where step j is made, naming the stance and where the walk stopped |
| *target* | no body matches, or the target cell holds another block | the compiler's output | what step j acts on is not there, naming what is |
| *pick* | the click meets something else first | the compiler's output | from where the body stands, step j's click lands on something else, naming it |
| *input* | a reading after the input did not hold: the hand, the seat, the sneak, the drop | the compiler's output | the game did not take step j as written, naming the reading |
| *yield* | a `yields` was not held in its window | a campaign's content | step j did not leave the stack it says |
| *outcome* | every step was made and `then` did not hold in its window | a campaign's content | every input was made, naming each that ended received or sent, and the condition did not come true |
| *refused* | the server refused a granted step's command, or the path holds an input the performer does not make | the toolchain | the step could not be applied, with the server's own words |

The author is told the play's id, the step by its index and as the document writes it, and the condition awaited; no line of the harness and no coordinate the author did not write, except a stance or a cell, which has no other name. A failed verb carries the same finding with no play: every class is then the compiler's output, the *outcome* included, because a verb's content is the engine's own.

### 6.2 The bot beside the trial

The trial and the bot answer different questions of one play, and neither stands in for the other. `tools/creator/staging-gate.py` already reads, as built, the build's `validation/plays.json` and `validation/trial-plan.json`, the campaign's `.out/trial-ledger.json` (`--campaign`), and two kinds of run: the critical path's run report (`--run-report`) and the world paths' merged runs (`--branch-runs`). A premise's state is the gate's one answer, `premise_state` over `premise_states` (spec-0149 §8, §9): **tried**, **red** or **untried**. The gate joins each `plays` row of the runs to the record by the play's id, and takes it only when the row's premise is the record's:

| The trial, and the bot | The gate |
|---|---|
| tried, and performed | admits |
| tried, and failed | refuses, naming the play, the finding's class and its step: the play held when a test body made its steps by the server's own functions from the state the build established, and did not when a client made them after walking there. A class of the compiler's is the engine's defect; *yield* and *outcome* are the campaign's, and name the three things that differ: the state the walk leaves, the input a client makes, the server that ships |
| red, and performed | refuses for the premise as spec-0149 §9 does, naming the trial's code and step; the reason adds that the bot performed it and that a performance clears no red |
| untried, and performed | refuses for the premise as spec-0149 §9 does; the reason adds that the bot performed it and that a performance tries no premise |
| red or untried, and failed | refuses for both |

- The gate prints `plays: k performed, f failed of N stated, over R report(s)`, `R` the critical path's report and each world run of `--branch-runs` that carries a `plays` record. A play the runs it was handed never reached is counted, and is a refusal exactly when those runs cover every exported path the build tree holds (the critical path and every world `validation/branch-plan.json` names), which is what the release ladder hands in.
- A run whose `plays.on_path` disagrees with the path it names, or whose row carries a premise that is not the build's, is refused as unreadable.
- `--stage-anyway` overrides each, printing each; `--coverage-only` asks none of them.
- The ledger is never written from a run report, and a red trial is never cleared by a green bot.

## 7. More than one member **[authored]**

- **A play is made by one body, and under the bot that body is the walking bot.** The format states no second performer, and this spec adds none.
- **The party run performs every play too.** The run with three more members (spec-0141 §6) walks the same path, so its walking bot makes the same steps with an idler, a late member and a returning member in the world. Its report adds, per play, `members`: for each member present, what every term of `passes` reads on that member's own holder after the outcome, and the count of the yielded item on that member. A `party` condition has one holder and reads the same for all.
- **The members' readings are reported, not judged.** Nothing a campaign declares says what a play leaves true for a member who did not make it, so no reading of a member fails a run; `docs/reference/multiplayer-semantics.md` gains the row that says so. The one thing the party run adds as a verdict is the play's own: it held with others present, or it did not.
- **Left open**: a play two members must make together, a member who makes a step of another's play, and a play made twice at once. Each is ADR-0041 §6 F6, and each needs a claim the engine does not prove before a performer for it means anything.

## 8. Where this is unsound, stated plainly **[authored, under ADR-0041 §4.10]**

1. **The bot is not the pinned client.** For one click the pinned client may send more than one packet, and it decides by running the game on its own side: a use in the air after a use on a block or a body that passes, the off hand after the main hand, a use at a point of a body before the use, a swing. The bot sends the one packet the step names. Content that answers one of the others is not exercised (U1).
2. **Three of the inputs are only sent.** A use and a blow on a body and a jump give a client nothing to read back, and a use in the air and a use on a block give only an acknowledgement the server sends before any of its own tests. That the game took them is seen only in the play's outcome.
3. **A pass is one performance, from one state, by one body.** It is the state that path reaches, once. A mechanism that fails on a second attempt, in another order, or for another member passes. A play on a path no run walked is not performed at all, and the gate counts it.
4. **The pick is the harness's, not the pinned client's.** It is a ray against the outlines the library holds, cast once from where the body stands; the pinned client picks every frame from an interpolated eye. The two agree on what the record reads; a block whose outline the library's data gets wrong is a pick the bot gets wrong.
5. **The window is read at a round trip.** The bot cannot say a condition came true inside `within` to the tick; only the trial can.
6. **A stack is found by its predicate, and a body by its selector, as the server answers them.** Two stacks the predicate cannot tell apart, or two bodies the selector matches at one distance, are taken in the order the server lists them.
7. **A granted step is not judged at all**, by design; the binding counts it.
8. **A human is not a bot.** The bot walks the proven leg, stands on the proven cell and clicks the proven point. Whether a person finds the thing, reads what to do, or makes the input in time is the playtest's.
9. **A verb performed as inputs is held to its engine marker only.** A verb whose emitter and model disagree in a way the marker does not show passes, as it does today.

**What the release ladder may conclude from a bot pass**: on this build, on the server the delve ships with, a client made every exported input of every path walked, the game's state took each one a reading exists for, and every play's stated outcome then held. **What it may not**: that any play is proven; that a premise is tried; that a play holds from another state, for another member, or under a person's hands; that a granted step can be done; that an input that ended sent or received was taken. No output of the harness or of the gate calls a performed play proven or tried.

## 9. The gallery **[authored, under spec-0039]**

This step adds no unit to `delvec schema --stage all`. What it owes is that the engine's own campaign is performed, and that every finding is seen red.

- **The gallery's plays are performed.** Every play spec-0147 §13 binds in the gallery primary is performed by `gallery bot` and by `gallery party bot` on the path each walks, and between them the plays and the collapsed verbs make every kind of §2 that is made, on foot and aboard, a granted `go` and a granted act. The jobs print the `input binding:` line, and `tools/ci/check-gallery-performance.py` fails each when an input the path states is not made or fails, and names as UNBOUND every kind, case and collapsed verb the path the job walks does not hold (criteria 6 and 7 say which are recorded debts).
- **Every collapsed verb form is performed.** For each row of §5 that collapses, and each form in it, at least one step of the gallery's exported paths is that form; the compiler's `perform binding:` line counts them and the coverage is asserted against the forms the table names.
- **Each finding class is proven red** by a test of the harness over a scripted server (a stance the walk cannot reach, a body the selector does not match, a block in front of the target, a hand that does not hold, a yield that does not come, a condition that stays false, a refused command), and two of them once on the pinned server in the closing round: the gallery with the function that answers the blade's blow removed is *outcome* naming the play and its last step, and the gallery with a block laid in front of a pressed block is *pick* naming the block.
- **`DW1179` is proven by a Rust test** that plants a disagreement between a press's own proof and the click question. No edit of a campaign should be able to raise it, so it has no probe.

## 10. The pages

- `docs/reference/compiler.md`: the format-23 `perform` step and its inputs, the oracles, the legs the waypoint export gains, the `perform binding:` line, and the row of `DW1179` on the page of the module that declares it.
- `docs/reference/player-inputs.md`: the records of this spec, already landed with it; the round that pays an unsupported line enters its reading there.
- `docs/reference/authored-content.md`: the creator-facing section — what the bot does with a play, the five words a step ends in, how a failed play is read and what each class asks of the author, and that a sneak in the saddle is refused at the run (§2.2).
- `docs/reference/tools.md`: the performer in the harness's inventory, the run report's `inputs`, `verbs` and `plays`, the staging gate's join and its printed count.
- `docs/reference/playtest-methodology.md`: what the ladder asserts at an input and at a play, in the place it says what it asserts at a ride and at a census; the ride's section re-stated as inputs.
- `docs/reference/multiplayer-semantics.md`: the row of §7.
- The `/new-delve` pages: in `references/ladder.md`, as mandatory steps for the agent, how the `plays` rows are read, that a performed play is neither tried nor proven, and the table of §6.2; in `references/when-red.md`, the eight classes by symptom with whose each is; in `references/hand-over.md`, the gate's count. A failed play of a class the compiler owns is an engine limit the agent records in its final report under the debug flag and does not work around; *yield* and *outcome* it repairs in the campaign. Nothing about a performance is a question to a person.

## 11. The code

| Code | Tier | Refuses | Quantifier | Judges (ADR-0041 §4.8) | Layer |
|---|---|---|---|---|---|
| `DW1179` | build | a press the engine answers two ways: a verb's own proof passes, and the click question finds no stance for it or a click that meets something else first | every act of every collapsed verb step, on every exported path | the engine's own output | the compiler's own (a Rust test) |

Widened, each keeping its number, tier and kind: `DW1162` (an act on a body the story has not stood where the step is made); `DW0311` and its family (a play's leg in the state it is walked: crouched, aboard).

No code is added for a failed performance: it is a finding of a run on a server, not a defect `delvec` can see. No check of vanilla behaviour is added: the readings of §2 are made once and recorded, and a performance judges what one build decides.

## 12. Where the line falls against steps 4 and 6

- **The bot is not a trial's instrument.** A trial is one server start with nothing walked, keyed by what it read, run when its key moves; a performance is a walk of a whole path on the shipped server, and belongs to a release candidate. Making the bot the trial of some plays would put the last rung in front of staging. The performer is nonetheless one function of a connected bot and a step, with no knowledge of a path, so a trial run by a bot can be built on it without change if spec-0149's refusals are ever to be narrowed that way.
- **`DW1164` stands as spec-0149 wrote it.** Of its two arms: a use held and released is made by the performer today, for the engine's own `shot` and `use-item` triggers, and stays refused in a play because a play needs a trial; a mount's jump is read and not built. A blow on a block is no arm of it: it is no kind of the alphabet (§2.2), so no instrument closes it.
- **Step 6 gets** the release comparison of ADR-0041 §4.9, which is run after the bot's walk and reads frames; and breaking, placing and striking a block, the three inputs a delve's player gains only with a stack that carries `can_place_on` or `can_break`.

## 13. What is read, what is unsupported, and who owes it

Read, with the site: every row of §2's table and every statement of §2.2 (`docs/reference/player-inputs.md`); the reach of a click (*Record: what a click reaches*, `docs/reference/authored-content.md`); that a sneak unseats a rider (*Record: what a trial's test body can do*, U4, the same page); the step kinds of the wire and their executors (the ground).

Unsupported, each owed by round 1 (§15) unless it says otherwise, entered in `docs/reference/player-inputs.md` with its site or its run; a reading that disagrees is entered as read and the rule that rested on it changed in the same round:

- **U1** what the pinned client sends for one click beyond the one packet. Nothing is built on it: §8 names it. Owed by nobody, and stands named.
- **U2** that the server answers a body's sneaking flag to a command the pinned tree holds (an `execute if predicate` written inline, over `entity_properties` and its `flags`). Should it not, `sneak` ends *sent*.
- **U3** that the server answers the count of an item a body holds with no change to the body (`clear` with a count of 0). Should it not, a yield is read as present or absent with `if items`.
- **U4** the `jumpBoost` the pinned client sends for a mount's jump. Owed by whoever first exports one.
- **U5** that a jump queued for one physics tick is one jump on the pinned server, read as the body leaving the ground and coming back. Nothing rests on it beyond the word *sent*.
- **U6** that every form of `interact` the compiler exports names a block or an area, so that the chat form `harness/src/executor/interact.ts` still holds is dead. Owed by round 3, by enumerating the forms the path writer can produce. Read by round 3 (`docs/reference/player-inputs.md` §5): every form names a block or an area, and a boxed block is clicked through its box, where format 22 still chats; format 23 clicks the box, and the chat form is dead with it.

## 14. What it changes in ADR-0041, and where spec-0147 and spec-0149 stand

**Corrected in ADR-0041, same branch**: §8's seventh step and §7's line on the executor say which step kinds collapse — those whose acts are inputs of the alphabet — and that a dialog's button, a container's screen and a fight stay step kinds of their own. The alphabet of §4.6 holds none of the three, so the sentence as written could not be met.

**Reported, for ADR-0041**: §4.9's release comparison is given to no step of §8. This spec names step 6 as its first possible owner and builds none of it.

**Against spec-0147 as landed** (nothing of it is edited here):

- **Paid there.** `strike-block` left the alphabet: the landed spec reads the handler in front of the block table (its §2.2, *Record: a blow on a block*), puts the kind with breaking and placing in its §2.3, and refuses it as `DW0100` (its probe `a-blow-on-a-block`); its acceptance criterion 2 binds to thirteen kinds. A mount's jump is `entity_action` with START_RIDING_JUMP in its §2.1 and in the packet record of `docs/reference/authored-content.md`. The boost the client sends stays unread (U4 here).
- **Still open, paid by this spec.** Its §5.2 proves a play's leg for a standing body or a rider and says nothing of a leg made while a `sneak` is held; its §5.3 proves a body at its mark and names the story's moves as a debt. This spec pays both (§3), in round 3.
- **Still open, replaced by this spec.** Its exported `play` step with `grant` and `transport`, its whole-play grant in the harness and the `granted` count of its run report are on `main` (§5, *What the grant's removal removes*), and are replaced by §3, §4 and §6 in rounds 3 and 4; its acceptance criterion 10 is superseded by criteria 6 and 9 below.
- **Owed, new.** A `sneak` held between a `mount` and its `dismount`, and a `mount` made while a sneak is held, are a dismount in the pinned game (§2.2), and `DW1160` refuses neither. Until it does, the performer's refusal is what says so, at the run.

**Against spec-0149 as landed**:

- **Paid there.** `DW1164` landed with two arms, a held `use-item` and a mounted `jump`; a blow on a block was never one of its arms, so there is no first arm to give a reason and a remedy. Its §4 names step 7's performer as the first candidate to close each arm, which §12 answers. A trial turns the body to the point of every act before making it (its §4, *The body faces what it acts on*; `rotate @s facing` in `compiler/trial/pack.rs`), so a `use-item` after an act is thrown one way in a trial and under the bot.
- **Still open, and stands named.** A use the game completes by itself after its duration (food, a potion) may need no release, which would narrow `DW1164`'s first arm with no new instrument. Nothing has read it.

## 15. The implementation cut

One feature branch, `feature/bot-performs-plays`, synced with `main` at `2fec945f6`, where spec-0147 and spec-0149 landed; each round keeps its own branch and enters by a local merge. Checked against the merged tree:

- **Rounds 1, 2 and 5 share no file and run together now.** Round 1 and round 2 each add test files of their own under `harness/test/` and edit no existing test file but round 1's `harness/test/crosshair.test.ts`; neither edits `harness/test/sim-bot.ts`, `harness/src/executor.ts` or the other's source. The performer reaches the aboard functions through a seam it takes as an argument (three functions: `mount`, `go` aboard, `dismount`), which round 1's tests fill with a scripted stand-in and round 4 fills with round 2's. Round 5 reads run reports and paths it writes as fixtures from §3 and §6, and needs no other round's code.
- **Round 3 is held** until the step that owns `critical-path.json` format 22 is finished: format 23 is written over it. It runs on a merge of that step's branch (`feature/content-writes-the-world`), whose development is over, and shares no file with rounds 1, 2 and 5.
- **Round 4 needs rounds 1, 2 and 3.** Round 6 needs 4 and 5. Round 7 is last.

1. **The performer, on foot.** `harness/src/input.ts` (the input record of §3, the five words, the pure decisions) and `harness/src/executor/perform.ts` (every kind of §2: the on-foot kinds made here, `mount`, `go` aboard and `dismount` through the aboard seam; the refusals of §2.2; the five packet writers, finding a body, the pick with its face, the readings; a function of a connected bot, a channel of questions to the server and a step, installed on no executor), with U2, U3 and U5 read into `docs/reference/player-inputs.md`. It reads the path from no file: its tests hand it inputs written from §3. Files: those two, `harness/src/crosshair.ts`, `harness/test/`, `docs/reference/player-inputs.md`. Proof: per kind, over a scripted client and server, the packet written field for field and the reading asked; each of *target*, *pick*, *input* and *refused* red on its own planted cause and silent without it; each case the performer does not make (a mount's jump, a sneak in the saddle, a mount made while a sneak is held) refused by name; the count of kinds answered, thirteen of thirteen, printed. Opus.
2. **The performer, aboard.** `harness/src/executor/aboard.ts`: `mount`, `go` aboard and `dismount` as functions of an input, lifted from `harness/src/executor/ride.ts`, which calls them and keeps its step until round 4. Files: those two, new files under `harness/test/`. Round 1 is on the branch first, so the functions take `harness/src/input.ts`'s `Input` and fill `executor/perform.ts`'s `AboardSeam` by its declared types (`aboardSeam`), and round 4 has no two types to join. The lift keeps what the ride tests script: the mount clicks with the library's `bot.mount`, finds the vehicle's body nearest the seat the ride names (its medium's first cell), and reads no stance; the dismount's eight ticks are counted on the clock its caller hands, the wall's under the ride step. Round 4, which removes the ride step and its tests, moves the click to the performer's `use_entity` writer with the body found, the turn to `aim` and the pick of §2.1, and hands the performer channel's clock. Proof: the harness's ride tests green unchanged; the three functions over a scripted client, a drive writing no `player_input` (so it neither sets nor releases a sneak) and a dismount writing exactly `shift: true` then `shift: false`. Opus.
3. **The export.** `Step::Perform` and format 23 in `crates/delvec/src/compiler/plan/path/`: the play's step re-stated where `compiler/play/record.rs` writes it today (`step_json`, `fill`), its `grant` and `transport` gone, the six verb kinds and the one `collect` form of §5 written as inputs, `aim`, `face` and `facing`, the body's `kind`, `at` and `box` from where the story stands it, `match` and `yields.give`, the `then` term, the shot's arc, tries and draw; every stance a walked position and its leg in the waypoint export, a crouched leg proven as one; `DW1179`, the widened `DW1162`; the `perform binding:` line; U6; a fixture campaign holding every collapsed form, built and committed as `harness/test/fixtures/critical-path-format-23-built.json` with its waypoints. Files: `crates/delvec/src/compiler/plan/path/`, `crates/delvec/src/compiler/play/`, `crates/delvec/src/compiler/play.rs`, `crates/delvec/src/compiler/nav/play.rs`, `crates/delvec/src/compiler/nav/route/`, `crates/delvec/src/compiler/waypoints.rs`, `crates/delvec/src/compiler/click.rs`, `crates/delvec/src/compiler/emit/mod.rs` where the exported path is filled, `crates/delvec/src/compiler/emit/manifest.rs` where each step is serialized (the `when` step's rows among them), `crates/delvec/src/compiler/entry.rs` (the rows owed), the code's registry, `crates/delvec/tests/it/`, the fixture and the harness test that parses its inputs, `docs/reference/compiler.md`. Proof: an agreement test of the harness holding every input the fixture exports to `parseInput`, no key unknown and none missing; every trial pack and `validation/trial-plan.json` of the gallery byte-identical before and after (a trial establishes an earlier play by its own `Granted`, §5); every collapsed form of §5 present in the fixture's path, the count printed against the table's; every stance of every `perform` step the destination of a waypoint leg, in order; a campaign with no play and no collapsed verb form changed differs only by the format number and the steps re-stated, the datapack byte-identical; `DW1179` on a planted disagreement; two builds byte-identical. Opus.
4. **The path under the performer.** `harness/src/critical-path.ts` at format 23, the `perform` step in `harness/src/sequencer.ts`, the oracles, the play under the bot (§4), the removals of §5 with their counts, the kinds that stay moved onto the performer's functions, the run report of §6. Files: `harness/src/critical-path.ts`, `sequencer.ts`, `executor.ts`, `report.ts`, `run.ts`, `shot.ts`, `play.ts` (removed), `harness/src/executor/` (the sixteen), `harness/test/` (with `play.test.ts`, `when.test.ts`'s rows and the two format-22 fixtures removed). Proof: the harness's whole test suite and type check; round 3's built fixture parsed and walked over a scripted server, every `perform` step passing and each of *given*, *leg*, *yield* and *outcome* red on its planted cause; a format-22 path, a `grant` key and an unknown input each refused; the file and line counts before and after. Opus.
5. **The gate.** `tools/creator/staging-gate.py`: the join of §6.2 over `premise_states` as built, the printed count, the unreadable report, the override lines; `validation/branch-runs.sh`, whose merged `branch-runs.json` carries no world run's `plays` record today, carries each. Files: those two, `tools/tests/`. Proof: the five cells of the table, each a test, in both directions; a report whose `on_path` disagrees refused; the count of a play no report reached, and its refusal when the reports cover every path; `--coverage-only` unchanged. Sonnet.
6. **The party, the gallery and the pages.** The `members` readings of §7; the gallery's binding assertions in the two bot jobs; the pages and the skill pages of §10; ADR-0041's corrected lines re-read against what was built. Files: `harness/src/party.ts`, `harness/src/party-live.ts`, `.github/workflows/ci.yml` (the two bot jobs' assertions; no job is added or renamed), `docs/reference/`, `.claude/skills/delvewright/skills/new-delve/`. Proof: the party run's tests; `check-dw-codes.py`, `check-diagnostic-messages.py`, `check-gallery-coverage.py`, `check-skill-page.py`, `check-reference-versions.py`, `check-party-semantics.py` and `check-required-contexts.py` green. Opus.
7. **Closing.** On the assembled branch, before the pull request opens: the whole test suite with `--no-fail-fast`; the gallery ladder (the baseline regenerated once, every row attributed; coverage; PackTest); `gallery trials`; both bot ladders, the gallery bot and the gallery party bot, each run report stating its plays performed; the view jobs; the two live reds of §9, each from a scratch copy of the gallery and restored from it. Proof: each green on one revision, named; the measurements below and acceptance criteria 6, 7 and 10 measured there and written into the closing commit body. Opus.

## Acceptance criteria

Checked against `cf5732aad`, again against `2fec945f6` after the sync, and against `b430fd8cc` merged: none holds at any, and each is what implementation owes. Each states what it binds to.

1. **The records are read.** `docs/reference/player-inputs.md` holds every row of §2's table with its site and, for U2, U3, U5 and U6, the reading or the run that settled each. Binds to four readings owed and two that stand named, the count stated with those that disagreed.
2. **Every kind has one answer.** A test of the harness enumerates the kinds from the committed fixture a `delvec` build wrote, crosses them with on foot and aboard, granted and not, and asks the performer of each case: exactly one of an input made or a refusal by name. It prints the cases, those made and those refused, the first equal to the sum of the other two. Binds to thirteen kinds; the cases refused are a jump aboard and a sneak held aboard, and no other. A blow on a block is no kind: the fixture cannot hold one, and the parser refuses an unknown `do` (criterion 9).
3. **The packet is the step's.** For each kind that is made but `go` and `wait`, over a scripted client, the packet written, or the library call made, carries every field §2 states, with the value the step gives: the cell, the face, the cursor and a rising sequence of a `use-block`; the target, the hand and the held sneak of a `use-body`; the status of a `drop`; the release of a held `use-item` after `for` ticks of the server's clock. A `use-body` made while a `sneak` is held writes `sneaking: true`. Binds to eleven kinds, each named in the test.
4. **A step ends in the word its reading earns.** Each kind ends as §2's last column says when its reading holds, and *failed* when it does not, one planted failure a reading: a stance not reached, a look not turned, a hand not holding, a seat not taken, a seat not left, a sneak not set, a drop that dropped nothing. Binds to the eight kinds that end performed, seven of them with a reading that can fail; a `wait` only passes.
5. **The export.** The gallery's exported critical path at format 23 holds a `perform` step for every play on it, with every key of §3 its inputs take, and holds no step of a kind §5 collapses; every stance of every `perform` step is the destination of a leg of the waypoint export, in path order; the path holds no `grant` and no `transport` of a play. Binds to every `perform` step of the gallery's exported paths, the count printed by verb and by play, neither zero.
6. **Every collapsed form is performed.** `delvec build` of the gallery prints `perform binding:` with every form of §5's collapsing rows counted at least once, and `gallery bot` performs each the critical path holds: its `verbs.by_verb` holds every collapsed kind the critical path holds, with no failure. Binds to the forms the table of §5 names, the count stated, and to one run. *This is a loosening, declared in those words (round 6): as first written, `gallery bot` performed every collapsed kind. Both bot jobs walk the critical path alone, and `expire` is a story world's by definition (a lapse is a world of its own), so no critical path can hold it; on the gallery at `de624b5da` the gathered use on a body (`collect:use-body`) is on 18 of the 26 world paths and not on the critical path either. `tools/ci/check-gallery-performance.py` prints each such kind as UNBOUND on every run, and it is a recorded debt: performed by no CI job until the release ladder's world runs walk it.*
7. **The gallery's plays are performed.** `gallery bot` and `gallery party bot` each end green with `plays.performed` equal to `plays.on_path`, not zero, and `plays.failed` zero; each row lists every step with the word it ended in; no row and no key of the report says granted for a whole play. Between the two runs every kind that is made is counted, on foot and aboard, and a granted `go` and a granted act. Binds to every play on the two paths and to the thirteen kinds that are made, both counts printed. *Recorded debt (round 6): the two runs walk one path, the critical path, so "between the two runs" is that path's inputs. On the gallery at `de624b5da` it makes twelve of the thirteen kinds and no `jump`, no `drop` on foot, no granted `go` and no granted act; each is on 18 of the 26 world paths. `check-gallery-performance.py` prints each case the path does not make as UNBOUND, never as a pass, until the gallery's critical path makes it or a world run of the ladder walks it.*
8. **A play fails by name.** Over a scripted server, one play is failed eight ways, each the finding class of §6.1 with its step, and in each the steps after the failed one are recorded as not made. On the pinned server, once: the gallery with the function that answers the blade's blow removed fails as *outcome* naming the play; the gallery with a block laid in front of a pressed block fails as *pick* naming the block. Binds to eight classes and two live runs.
9. **No second way.** The harness refuses a format-22 path, a `play` step, a `grant` key and an input it does not know; no file under `harness/src/executor/` executes a step kind §5 collapses; the sequencer's dispatch holds eleven kinds. Binds to four refusals and to the dispatch's own switch, its arms counted.
10. **The build is outside all of it.** `delvec build` of the gallery with no run report beside the tree, with a green one and with a red one writes three trees with one `manifest.json`; `delvec trial --status` prints the same states for all three. Binds to three builds.
11. **The engine does not disagree with itself.** `DW1179` is raised on a planted disagreement and on no press of the gallery, the count of presses asked printed. Binds to every act of every collapsed verb step of the gallery's paths.
12. **The gate joins.** `staging-gate.py` answers the five cells of §6.2 as the table says, prints `plays: k performed, f failed of N stated, over R report(s)`, refuses a play no report reached exactly when the reports cover every exported path, and prints one `OVERRODE` line a refusal under `--stage-anyway`. Binds to five cells, two coverage cases and one override.
13. **The party.** The party run's report holds, for every play it performed, a `members` row a member present, and no member's reading fails the run. Binds to every play on the party path and to the members present at each, both counts printed.
14. **The pages.** The pages state what §10 lists; `check-dw-codes.py`, `check-diagnostic-messages.py`, `check-gallery-coverage.py`, `check-skill-page.py`, `check-reference-versions.py` and `check-party-semantics.py` are green.

## Measurements this spec states

Written into the commit bodies that land the implementation: the files and lines of `harness/src/executor/` before and after the collapse; the step kinds of the wire before and after; the gallery's `perform binding:` and `input binding:` lines for both bot runs; the wall time of `gallery bot` and of `gallery party bot` before and after, on one machine; the count of presses `DW1179` asks; the readings of §13, with those that disagreed.
