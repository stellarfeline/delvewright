# Action combat on the pinned game — what vanilla 1.21.11 gives a fight

Reader: whoever builds or judges the combat system of ADR-0043. It records what Minecraft Java 1.21.11, with a vanilla client, a datapack and a resource pack and nothing else, lets content tell apart, impose, time and show in a fight. Every line carries one mark. **[jar]** is read from the pinned client jar, the class and method named. **[probe]** is measured on the pinned server by `validation/combat-probe`. **[demo]** is a mechanism the mounted-knight demo level runs on the pinned server (content repository, branch `demo/mounted-knight`, its `design/hits.py` and `design/knight.py`); it is used there and was not re-measured here. **[record]** points at another page of `docs/reference/`. **[derived]** is arithmetic over marked lines. **[authored]** is a judgement made here. **[unverified]** is a statement nothing above supports yet; nothing is built on one before it is measured. Vanilla facts are established once and treated as constant.

## Read sites

- **The jar.** The pinned client jar `minecraft-1.21.11.jar` (sha1 `ba2df812c2d12e0219c489c4cd9a5e1f0760f5bd`), renamed through the official client mappings (sha1 `031a68bebf55d824f66d6573d8c752f0e1bf232a`) and decompiled for reading only; the remapper, the decompiler and the decompiled source are no part of this repository. Classes read: `PiercingWeapon`, `AttackRange`, `SwingAnimation`, `SwingAnimationType`, `KineticWeapon`, `UseEffects`, `BlocksAttacks`, `Weapon`, `UseCooldown`, `Consumable`, `ItemUseAnimation`, `DataComponents`, `EnchantmentEffectComponents`, `Enchantment.doLunge`, `EnchantmentHelper.doLungeEffects`, `ApplyEntityImpulse`, `RunFunction`, `ServerGamePacketListenerImpl.handlePlayerAction`, `Minecraft.startAttack`, `continueAttack`, `startUseItem` and `handleKeybinds`, `MultiPlayerGameMode.piercingAttack`, `Player.cannotAttackWithItem`, `onAttack` and `tick`, `LivingEntity.aiStep`, `hurtServer`, `stabAttack`, `getCurrentSwingDuration` and `updatingUsingItem`, `ServerPlayer.updateUsingItem`, `ServerEntity.sendChanges`, `ClientPacketListener.handleSetEntityMotion`, `Attributes`, `InputPredicate`, `Mannequin`, `RideCommand`, `Camera`, the item model property classes under `client/renderer/item/properties`, and the data files `data/minecraft/enchantment/lunge.json` and `data/minecraft/tags/damage_type/`.
- **The probe.** `validation/combat-probe/run.sh` starts the pinned server jar (sha256 `f83b8e093865806f931c7e34aae41b177d4c076335263dd124c75d6d65dd1726`, printed by the run) on a flat world with the datapack `validation/combat-probe/dp`, and `probe.mjs` drives one bot of the harness's pinned library (`mineflayer` 4.37.1) and asks the server's console each question; every command's reply is kept in `result.json`. Two runs agree on every reading below. The bot is not the vanilla client: what a vanilla client does with a packet is **[jar]**, never **[probe]**.

## 1. Inputs content can tell apart

| Input | How content sees it | Delay to the server's knowledge | What it does besides | Mark |
|---|---|---|---|---|
| forward, backward, left, right, jump, sneak, sprint | the seven flags of `player_input`, asked by an entity predicate `type_specific: {type: player, input: {...}}` in any `execute if predicate`, advancement or enchantment requirement | one way of the connection; the client writes the packet when the set of flags changes | jump, sneak and sprint also do what the client does with them (a jump, a crouch, a sprint); an attribute removes the movement where wanted (`jump_strength` 0, `sneaking_speed` 1) | **[jar]** `InputPredicate`, `LocalPlayer` (the packet is sent when the key presses differ from the last sent); **[record]** `player-inputs.md` §2, §4 |
| attack pressed, against a body, a block or the air | the held item carries `minecraft:piercing_weapon`: the client then sends the `STAB` player action on **every** attack click whatever is under the crosshair, and the server runs the item's enchantment effects `minecraft:post_piercing_attack`, among them `run_function` | one way; the function runs inside the packet's handler, before the tick's own functions | the game's own stab along the look line, which `minecraft:attack_range {max_reach: 0}` empties; the attack cooldown restarts (`Player.onAttack`); the arm swings | **[jar]** `Minecraft.startAttack`, `handlePlayerAction`, `PiercingWeapon.attack`, `Enchantment.doLunge`; **[probe]** T1: one click in the air ran the function once; without the component the same packet ran nothing |
| attack + a direction or a flag | the effect's `requirements` test the input predicate in the same handler | none beyond the click | nothing | **[probe]** T1b: with `backward` held a second effect ran, released it did not |
| attack held, attack released | **not distinguishable**: the client repeats nothing while the button is held on a piercing weapon, and sends nothing on release | — | — | **[jar]** `Minecraft.continueAttack` |
| an attack click refused by the client | `minecraft:minimum_attack_charge` above 0: the client drops the click until the cooldown set by `attack_speed` has run that share, with no swing; the server applies the same test with five ticks of tolerance | — | a dropped click is not buffered anywhere | **[jar]** `Player.cannotAttackWithItem` (client margin 0, server margin 5); **[probe]** T1: at a ten-tick cooldown, twenty clicks a tick apart ran the function four times |
| use pressed and held | an item with a use (`consumable`, `blocks_attacks`, a bow, a spear): `minecraft:using_item` is granted on every tick of the use; its reward function revokes it | one way, then once a tick | the item's own use: its animation, its slow-down (`use_effects.speed_multiplier`), its effect if the use completes | **[jar]** `ServerPlayer.updateUsingItem`; **[record]** `vehicles-animals-and-targets.md` §9; **[demo]** the drink |
| use released | the first tick on which the advancement is not granted | one way plus one tick | nothing | **[derived]** |
| attack during a use | **swallowed by the client**: attack and use clicks are discarded while an item is in use | — | — | **[jar]** `Minecraft.handleKeybinds` |
| hand swap | the two hand stacks change places on the server; content sees the off hand's stack | one way | the stacks really swap and the use in progress stops; swapping back is a visible flicker | **[jar]** `handlePlayerAction`, `SWAP_ITEM_WITH_OFFHAND` |
| drop | the stack leaves the hand; a `minecraft.dropped` statistic objective or the item entity says so | one way | the item is on the floor and must be taken back and returned; changing the held item's type restarts the cooldown | **[record]** `player-inputs.md` §2; **[unverified]** the statistic's criterion name on this version |
| hotbar slot | `SelectedItemSlot`, or which slot's stack `weapon.mainhand` is | one way; the client shows the new item at once | no command sets the selected slot, so a slot is a state the player is left in, not a button | **[record]** `player-inputs.md` §2, and the roots of `crates/delvec/data/commands-1.21.11.json`, none of which selects a slot |
| double tap, charge, button sequences | derived by content from the ticks at which a flag or a click was seen | as its parts | as its parts | **[derived]** |

Two side effects bound the design. A change to the held stack that keeps the item type — a component swapped, a model swapped — neither restarts the attack cooldown nor ends a use; a change of type does both (**[jar]** `Player.tick`, `LivingEntity.updatingUsingItem`), which is how the demo breaks off a drink. And the five-tick server tolerance means the server cannot be the strict keeper of a cooldown shorter than five ticks; the client is.

## 2. Movement imposed on a player

A player's body is simulated by its own client; the server keeps a copy it does not move (**[record]** `body-movement.md` §8). Three things move a client-run body without a teleport.

- **`apply_impulse`.** The enchantment entity effect adds a vector to the body's velocity, in the body's **own look frame** (`direction` through the look angle, then `coordinate_scale`, then a level-based `magnitude`), marks the body for a velocity packet, and gives a player ten ticks of grace during which the movement handler's `moved wrongly` test is not applied (**[jar]** `ApplyEntityImpulse`, `ServerEntity.sendChanges`, `ServerGamePacketListenerImpl.handleMovePlayer`). The client **sets** its velocity to the packet's (**[jar]** `handleSetEntityMotion`). Vanilla's own Lunge is this effect at `0.458` a level, on the attack click (**[jar]** `lunge.json`). An impulse along the look frame is one effect and no arithmetic; an impulse along a world direction is six one-axis enchantments whose levels are scores, worn for one tick, about seventy commands (**[demo]** `throw`).
- **Attributes the client reads.** `gravity`, `movement_speed`, `jump_strength`, `sneaking_speed`, `step_height`, `knockback_resistance`: a modifier is sent to the client, which then simulates with it. `gravity` 0 is the hang in the air; `movement_speed` down is the slow of a stagger (**[jar]** `Attributes`; **[record]** `body-movement.md` §3, §5; **[demo]** the stagger).
- **The game's own knockback.** A `damage … by <body>` pushes the victim away from the source's position with a strength of `0.4`; `knockback_resistance` scales it (**[jar]** `LivingEntity.hurtServer`, `knockback`; **[record]** `vehicles-animals-and-targets.md` §8; **[demo]**).

A teleport moves the body at once and is not smooth; it is kept for resets.

**Measured [probe] T2.** On a standing body, one impulse of magnitude 1.0 upward produced one velocity packet; a second, thirteen ticks later, and a third, a hundred and seventy later, produced the same packet, so the server's copy did not carry the first impulse into the second. The server's own `Motion` for the player read `0.456` upward four ticks after an impulse and the resting `-0.0784` sixty ticks later. The bot's body did not leave the floor and its library decoded the packet as `(1, 0.998, -0.767)`: the pinned bot library does not read this version's velocity packet, so **no trial of imposed movement can be judged by the bot's position until the harness decodes it**. **[unverified]**: whether two horizontal impulses in quick succession add on the server's copy (`LivingEntity.aiStep` scales the copy by `0.98` a tick and nothing read zeroes it on flat ground).

**Behaviour under latency [derived], not measured with an induced delay.** With `L` the one-way delay: an impulse content decides on (a knockback) begins on the client `L` after the server's tick; an impulse a player asks for (a dodge) begins `2L` plus up to one tick after the key. At a round trip of 50, 100 and 200 ms that is 50 to 100, 100 to 150 and 200 to 250 ms from key to first movement. After onset the motion is the client's own and is smooth at any latency. The server learns where the body went `L` later, so every server-side test of a player's position reads a body `L` in the past.

| Wanted | Mechanism | Verdict |
|---|---|---|
| dodge, lunge | `apply_impulse` in the look frame, on the click or on a flag | works; onset a round trip late, which a 200 ms player feels as a sluggish start |
| launch, knockback | `apply_impulse` by world direction; the game's own push | as well as an action game: the victim does not expect zero delay |
| hang in the air | `gravity` modifier, with an impulse that cancels the fall | works; begins one way late |
| root, slow | `movement_speed` modifier | works; one way late |
| turn the player, lock the look | `rotate` sets the look at once, against a mouse the client keeps reading (**[unverified]** on a vanilla client beyond the demo's nod) | out of reach as a smooth thing; usable as a small nod on a hit (**[demo]**) |

## 3. Timing states

| State | Mechanism | Delay | Verdict |
|---|---|---|---|
| a blow with a wind-up, an active window and a recovery | the click is only a signal (§1); content runs the phases as scores a tick and resolves the hit itself with `damage … by` | the click's one way; phases in ticks of 50 ms | works with a cost: a tick is three frames of a 60 Hz game, and the hit is confirmed to the player a round trip after it lands |
| attack lock-out, recovery | on the client, `minimum_attack_charge` with `attack_speed`; on the server, the action's own state | client: none; server: the modifier's one way | as well as an action game on the client side; a refused click is not buffered |
| input buffer, cancel windows, combo strings | only on the server: the item takes every click (`minimum_attack_charge` 0) and content keeps the last click's tick | the click's one way | works; the arm also swings on clicks content refuses |
| invulnerable frames | every blow of the system is content's own, so the window is a score test before the hit; for the game's own sources, the `damage_immunity` effect or Resistance V | server-side, so it begins one way after the key | works; see §7 for what latency does to the window |
| stagger | content drops the victim's action; attributes slow it; a change of item type ends a drink, a draw or a block; the camera nods | victim's client one way late | works (**[demo]**) |
| guard | `blocks_attacks`: angle, delay, reduction by damage type, a tag that bypasses it | the game's own | as the game does it; the reductions tell blows apart by damage type (**[demo]**) |
| guard break | the attacker's item carries `weapon {disable_blocking_for_seconds}`; the game disables the shield with its sound and cooldown | the game's own | as the game does it (**[jar]** `BlocksAttacks.disable`; **[demo]**) |
| parry | the tick a use began against the tick a blow touches | the key's one way | works; the window is judged on the server |
| riposte, backstab | a target's state or bearing read when the attacker's action starts | none beyond the action | works |
| poise | a score | none | works |
| several hits in one second | a damage type in `#minecraft:bypasses_cooldown` lands every hit; any other lands only the excess over the last hit for ten ticks | none | works (**[jar]** `LivingEntity.hurtServer`; **[probe]** T6: two hits of 5 in one tick took 4.92 once without the tag and twice with it) |
| hit stop | an enemy's clip and movement are content's and can be held; `tick freeze` stops the world for everybody | — | for the enemy, works in ticks; for the player's own body and camera, **out of reach** |

## 4. Gauges, and where they are shown

A gauge is a score. Places a vanilla client draws one: the experience bar and its level number (`xp set`); the action bar line (`title … actionbar`), whose text can be bar glyphs of a resource-pack font; boss bars shown per player (`bossbar set … players`), with a name, a colour and a value; absorption hearts over the health row (`max_absorption`); the game's own health, armour and food rows, which stay what they are; a title or subtitle for a moment's word. **[authored]** verdict: bars at the fixed places are as good as an action game's; a gauge anywhere else on screen needs a font whose glyphs are shifted, **[unverified]** on this version. A display entity cannot ride a player (**[jar]** `RideCommand`: a player is refused as a vehicle), so a gauge hung on the player's own body trails it by a round trip.

## 5. What the player sees of their own blows

- **The swing.** `minecraft:swing_animation {type: none | whack | stab, duration}` on the held item; the client plays it on the click with no delay, in first and third person, and `duration` stretches it. Mining fatigue lengthens it by two ticks a level and haste shortens it (**[jar]** `SwingAnimation`, `LivingEntity.getCurrentSwingDuration`).
- **The use poses.** Twelve: `none`, `eat`, `drink`, `block`, `bow`, `trident`, `crossbow`, `spyglass`, `toot_horn`, `brush`, `bundle`, `spear`; drawn by the client while the use is held, in both views (**[jar]** `ItemUseAnimation`, `AvatarRenderer`).
- **The item's model.** `minecraft:item_model` names a resource-pack model with its own display transforms per view; the model can choose among models on the client by whether the item is in use, for how long, by a cooldown, by a component and by whether a key is down (**[jar]** `IsUsingItem`, `UseDuration`, `Cooldown`, `ComponentMatches`, `IsKeybindDown`). A pose that follows a held use therefore changes with no delay; a pose content switches arrives one way late.
- **Things in the world.** An arc, a trail, a flash: display entities and particles content summons where the blow is. They appear a round trip after the click.
- **A stand-in body.** Hiding the player and drawing a rig in its place fails for the player's own eyes: the rig cannot ride the player and so follows a round trip behind. Other players see a rig as they see any enemy.
- **The camera.** `camera_distance` scales the third-person distance; nothing chooses the view, follows a target or shakes. A lock-on camera is **out of reach**. **[authored]** What replaces it: a mark on the chosen target, and the action's own aim turned toward that target within a stated angle when the hit is resolved.

## 6. Enemies

- **A body content moves.** An assembly of display entities on a root, posed by authored clips, turned continuously by a teleport of the root, with hitboxes of `interaction` entities (spec-0082, spec-0094); the demo's knight is one, mounted and on foot, with phantoms (**[demo]**).
- **Hit shapes that follow the drawn weapon.** Points along the weapon computed from the same pose as the drawn parts, each a selector box tested against each player, emitted as one line a point a tick (**[demo]** `hurt/`); the demo measures them where the body is drawn, two ticks behind the server's pose.
- **Tracking, reading the player.** The bearing and distance of a target are selector and `facing` arithmetic; a drink, a draw and a raised shield are seen through `using_item` (**[demo]** the charge at a drinker).
- **Launch and juggle.** A body the game moves takes a written `Motion`. **[probe]** T7: a zombie with its AI and a speed of nothing, written `Motion` `0.9` upward, rose 4.9 blocks in eleven ticks; written `0.6` again as it began to fall, it rose to 7.2 and landed thirty-three ticks after the first launch. With `gravity` 0 and `0.5` upward it was 11.4 blocks up and still rising after thirty ticks, and fell when the attribute was restored. A body with `NoAI` is not moved (**[record]** `body-movement.md` §10); an assembly's root is moved by content, which then owns the arc.
- **Several at once, and the cost.** **[unverified]**: no tick time was measured here. **[authored]** The count of commands is the first estimate: an idle fighter a few tens a tick, an enemy in its active window one line a hit point a player. The instrument for the measurement is the server's own `tick query` under bots.

## 7. What latency does to a judgement

**[derived]** With `L` one way, a reaction time `R` and a 50 ms tick: a player sees a blow begin `L` after the server starts it and their answer reaches the server `L` after they give it, so the shortest wind-up a player can answer on sight is `2L + R` plus up to a tick. With `R` 265 ms (§8) that is 6.3 ticks at no delay, 8.3 at a round trip of 100 ms and 10.3 at 200 ms. The demo's shortest wind-up is sixteen ticks. The same `2L` shifts every window judged on the server: a dodge pressed as the blow visibly lands reaches the server a round trip after the blow did.

## 8. Established practice

| Rule | Standing |
|---|---|
| A move is startup, active and recovery frames; what it leaves the other in is hit stun or block stun; the difference is frame advantage | **cited** as the fighting-game community's practice (the frame-data glossaries of the Dustloop wiki) |
| A move is answered on sight when its startup is about 16 frames of 60 or more; a simple reaction to one expected signal is about 265 ms; several possible signals make it slower | **cited**: "On Reaction Times", ki.infil.net |
| A dodge roll of the Dark Souls III kind is invulnerable for 13 frames of 60 and lasts 25 until the load is heavy | **cited** from community posts a search returned; no authoritative table was found, so the figures are an order of size and not a measurement |
| Stamina pays for attacks, dodges and blocks and returns after a pause; an emptied stamina under a block breaks the guard | **authored** from general knowledge of the souls games; numbers are not cited |
| Poise absorbs a blow's stagger until it is spent; some attacks carry extra poise while they run | **authored** from general knowledge of the souls games |
| A jump off an enemy cancels the move in progress and gives aerial moves back; varied moves raise a style rank, a hit taken lowers it | **cited** for the cancel (published guides to Devil May Cry 5's enemy step); **authored** for the rank's rule |
| A cancel is permitted in named windows of a move, often only when the move has hit | **authored** from general knowledge of the practice |
| A juggle is limited by making each further hit in the air less effective | **authored** from general knowledge of fighting games' hit-stun decay |
| A short freeze on impact sells a hit | **authored** from general knowledge of the practice |
| The server favours one side when the two disagree in time | **cited** for the idea of compensating a judgement for delay: Y. Bernier, "Latency Compensating Methods in Client/Server In-game Protocol Design and Optimization", GDC 2001; **authored** for applying it to the defender by holding a hit |

Every source above is ideas only (ADR-0013); none is licensed to this project and no text or number is copied as data beyond the figures named.

## 9. What vanilla datapack projects have shown

Ideas only; no file of either was opened and no code was read. *True Combat* (a datapack for 1.21.3, Apache-2.0 by its listing) lists blocking, stamina that attacking, dashing and being hit spend, parry and riposte, dashing, backstabs and a poise break at empty stamina, for players and for armed mobs. *Cyan's Legacy: Art of Combat* (a datapack for 1.20.6) lists stamina, armour weight, poise, dashing and blocking. Both show that the souls vocabulary exists in datapacks; neither listing says how an input is read or how a gauge is drawn, and both predate the components of §1 that make the attack click visible in the air.

## Unverified, gathered

The drop statistic's name; what a `rotate` feels like on a vanilla client; whether horizontal impulses add on the server's copy; shifted-glyph fonts on this version; the cost a tick; a vanilla client's behaviour for every line marked **[jar]** and not **[demo]**, which was read and not watched.
