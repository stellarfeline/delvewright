# Content a campaign authors

This page is for the agent that writes a campaign's own content in the game's own form (spec-0144): what the engine admits, what it refuses and the repair, and, as its record half, what each row of the engine's tables rests on.

## A stack's components

Every item stack — a class kit entry, a `loot` fill, a `give-item`, a worn piece, a drop — takes `components`: a map from a component id of the pinned game to its value in the game's own JSON form (`{"rarity": "epic", "lore": [{"text": "Forged at the tide"}]}`). A key with no namespace is in `minecraft:`; `"!<id>": {}` removes a component the item has by default.

| Refused | Code | Repair |
|---|---|---|
| a key the pinned `data_component_type` registry does not hold | `DW1148` | write a component the game registers; the message names the nearest |
| `custom_name`, `enchantments`, `stored_enchantments`, `potion_contents`, `fireworks` | `DW1152` | write the stack's own field (`name`, `enchantments`, `contents`, `fireworks`) |
| a component of any class but `none` | `DW1149` | remove it; only what changes how a stack looks, sounds, reads or strikes is admitted |
| a top-level `custom_data` key that begins `dw_` | `DW1150` | name the key outside the prefix; the engine's mark and the author's data are one compound on the stack |
| a removal whose value is not `{}`, a `null`, one component under two keys | `DW0100` | as the message says |

Admitted (class `none`): `banner_patterns`, `base_color`, `break_sound`, `custom_data`, `custom_model_data`, `damage_resistant`, `dyed_color`, `enchantable`, `enchantment_glint_override`, `item_model`, `item_name`, `lore`, `minimum_attack_charge`, `profile`, `rarity`, `repair_cost`, `swing_animation`, `tooltip_display`, `tooltip_style`, `trim`, `unbreakable`, `use_cooldown`, `weapon`.

What the engine checks is the key and its class. Whether the game accepts the value is judged by the pinned server: the generated class-apply PackTest asserts each authored component of a kit stack, as an exact item-predicate test, on the player handed it.

## A campaign's `content/`

A campaign directory may hold `content/` beside its stage documents. A file at `content/<kind>/<path>.<ext>` ships in the delve's datapack at `data/<campaign id>/<kind>/<path>.<ext>`; it cannot reach another namespace.

**The kinds.** `function` (`content/function/<path>.mcfunction`), and as `.json`: `advancement`, `predicate`, `enchantment`, and the tags `tags/function`, `tags/item`, `tags/block`, `tags/entity_type`, `tags/enchantment` (`{"values": [...]}`). Every other directory is refused.

**A file.** Each path segment takes only `a-z`, `0-9`, `_`, `-` and `.`. A file is UTF-8 with no byte-order mark and lines ended by `\n` alone. Every file ships or is refused; there is no ignore list, and a symbolic link is refused.

**Names.** A position is the compiler's, so content names things and never holds a coordinate. Run `delvec names <campaign>` before writing a file under `content/`, and take every name from its output.

| Name | Takes | Expands to |
|---|---|---|
| `{{pos:<anchor>}}` | a point anchor | `x y z` |
| `{{box:<id>}}` | a region anchor, an `area/…`, a `node/…` | `x1 y1 z1 x2 y2 z2`, the low corner then the high (what `fill`, `clone` and `if blocks` take) |
| `{{within:<id>}}` | the ids `box` takes | `x=…,dx=…,y=…,dy=…,z=…,dz=…`, for inside a selector's brackets |
| `{{body:<id>}}` | an `npc/…`, `actor/…`, `wave/…` | a whole selector for that body or those bodies; an NPC's and an actor's carry `limit=1`, so they stand where a command takes one entity |
| `{{own:<path>}}` | a path `content/` holds | `<campaign id>:<path>` |
| `{{score:flag/<id>}}`, `{{score:state/<id>}}`, `{{score:condition/<id>}}` | a flag a campaign sets, a declared datum, a declared condition | a score holder and an objective, two tokens: `if score {{score:flag/gate-open}} matches 1`. Read only: a write through it is `DW1150`. A flag reads 1 once set, and a condition 1 while it holds; test either with `matches 1`, never `matches 0` |

A name is read everywhere in a file, quoted strings included, so `{{` cannot stand for itself: write the two characters apart. A JSON resource takes only `own`.

**What a function line may do.** Every line is read by the command tree the pinned game parses, at the level a delve's functions run at. Reading anything is admitted: a score, a tag, a block, a body. Writing is judged by what the clause writes:

| A line that | Code | Repair |
|---|---|---|
| does not parse, or needs a level above a function's (`op`, `stop`, `ban`, …), a macro line included | `DW1147` | write a command the game parses at `function-permission-level=2` |
| names an id no pinned registry holds, or one in the campaign's namespace it does not ship | `DW1148` | name a registered id, or ship the file |
| calls a function that is not the campaign's own | `DW1148` | call `{{own:<path>}}` of a file under `content/function/` (`#` before a tag) |
| writes blocks at a coordinate written as numbers | `DW1171` | name the target: `{{pos:…}}`, `{{box:…}}`, or `~x ~y ~z` under `execute positioned {{pos:…}} run` |
| writes blocks in a form the engine does not read (below) | `DW1149` | write blocks in a form that is read |
| writes blocks at a place computed when it runs, or a block a macro decides | `DW1149` with no frame; bounded inside its function's frame | name the place, or declare a frame (`frames[]`) |
| makes a body (`summon <type> {{pos:…}} [<data>]`, or offset under `execute positioned {{pos:…}} run`) | read; at a computed place, bounded by its function's frame (any cell of it) and `DW1149` with none; `DW1149` at a numeric place, of a body whose row is solid or changes blocks; `DW0731` of a body that runs commands | name the place; make a body that stays out of the way |
| writes the content's own bodies (`kill`, `damage`, `effect`, `attribute`, `ride`, `rotate`, `data`, `item`, `teleport` of a selector carrying a tag only content's own `summon`s give) | read | — |
| writes a body the engine owns, otherwise than by name, or any way but `put-body` | `DW1150` | select only the bodies the content made, by the tag they are born with |
| moves an NPC or an actor by its name (`teleport {{body:…}} {{pos:…}}`) | `DW1149` until the account of where an engine body stands takes it | move it with `move-npc` or `move-actor` |
| moves the party or a member, or writes a player otherwise (`teleport @a`, `tp @p`, `effect clear @a`, `attribute`, `item … entity @a`) | `DW1149` | the story's own `teleport`, `clear-effect` or `give-item` |
| gives the party an effect (`effect give @a <effect> <seconds> …`) or strikes lightning (`summon minecraft:lightning_bolt {{pos:…}}`) | read as `give-effect` or `lightning` where the line is dated; where it is not, bounded: the effect may be on the party anywhere it stands, and the bolt may strike its place at any time (`DW0943`, `DW0958` judge it so) | write it plainly, in a function a task's completion or a consequence runs, to be leaned on |
| hands a stack (`give @a <stack> [<count>]`) | read as `give-item` where the line is dated; where it is not, the stack may be held and is never counted on — a lily pad or frogspawn so handed is one a member may place on any water; `DW1149` where it carries a component a typed field owns | hand a story item plainly from a dated line, or with `give-item` |
| takes a stack (`clear @a <item> [<count>]`) | read for one bare item the story never names; `DW1149` otherwise | take back only what content gave |
| harms a player | read only as `execute as {{caught:<id>}} run damage @s <amount> [<type>]` for a volume the content deals, or a striking body made inside one; `DW1174` otherwise; `kill` of a player is `DW1149` | declare the volume with `dealt_by: content` and aim at its caught members |
| sets a rule of the world (`gamerule … <value>`, `difficulty <level>`, `time set`, `weather`, `team` writes, …), or writes a store that is the engine's | `DW1150` | remove it, or name the store as the content's own: a literal name, outside `dw.` (objectives) and `dw_` (tags), in the campaign's namespace (storages, bossbars, advancements, stopwatches) |
| acts on the server (`reload`, `datapack enable`, …) | `DW1151` | remove the line |

**What a JSON resource may hold.** The engine reads its discriminators and its references; the pinned game judges the rest when it loads the pack.

| A resource that | Code | Repair |
|---|---|---|
| does not parse as JSON, or is a tag with no `values` array | `DW1145` | write it as the game's JSON |
| names a trigger, a loot condition, an effect component, an effect `type` or an attribute the pinned game does not register | `DW1148` | name one the game registers; the message says which registry |
| names a tag value, an item, an enchantment or a tag of them that neither the game nor the campaign has | `DW1148` | name a registered id, or ship the file (`{{own:<path>}}`) |
| has a `parent`, a `rewards.function`, a `run_function` or a `reference` naming nothing the campaign ships | `DW1148` | point it at the campaign's own advancement, function or predicate |
| rewards `loot`, `recipes` or `experience` | `DW1149` | remove it; reward with a function of the campaign's own |
| carries an enchantment effect that writes blocks, makes, moves, harms or changes a body, or that no row of the table reads (`replace_block`, `summon_entity`, `damage_entity`, `apply_mob_effect`, `damage_protection`, …) | `DW1149` | remove it; what sounds, draws, tunes a blow or calls the campaign's own function is admitted |

Admitted enchantment effects: the components `ammo_use`, `armor_effectiveness`, `block_experience`, `crossbow_charge_time`, `crossbow_charging_sounds`, `damage`, `item_damage`, `knockback`, `mob_experience`, `projectile_count`, `projectile_piercing`, `projectile_spread`, `repair_with_xp`, `smash_damage_per_fallen_block`, `trident_return_acceleration`, `trident_sound`; the components that hold effects, `post_attack`, `post_piercing_attack`, `hit_block`, `tick`, `projectile_spawned`, `location_changed`, judged by the effects they hold; the effects `play_sound`, `spawn_particles`, `change_item_damage`, `all_of` (judged by its members) and `run_function` of a function the campaign ships; `attributes` changing `attack_damage`, `attack_knockback`, `attack_speed`, `sweeping_damage_ratio` or `luck`.

**An enchantment on a stack.** A stack's `enchantments` names a pinned enchantment or `<campaign id>:<path>` of a file under `content/enchantment/`; any other id is `DW0433`.

**Calling a function from the story.** `{"type": "run", "function": "<path>"}` in any effect bundle calls the file `content/function/<path>.mcfunction` (the path, with no extension and no namespace) where it stands in the bundle, in the same tick. With no `audience` and no `in` it is one call and the function is promised no executor and no position; with an `audience` (`party`, `actor`, a wave's or an actor's bodies) or an `in` it runs once as each one addressed, at its place. A path the campaign ships nothing at is `DW1148`; `repeat` on it is `DW1102` (a function that wants a cadence schedules itself); a function that calls itself with no count that bounds it is `DW0984`. Take the path from the `{{own:<path>}}` rows of `delvec names`.

At the build, a file whose shipped path the engine also writes, and a store a line of the engine's own names, are `DW1150`: rename the file or the store. A function nothing calls is counted and shipped.

### Writing blocks

A function may lay and clear blocks, and the engine proves every claim again on the world the line leaves: a way it opens is open after it, a floor it lays is stood on, a block it lays is judged by the signal rule beside every block of the world.

**The forms read.** `setblock <pos> <block>` (bare, `replace`, `strict`; `keep` may leave what the cell held), `fill <box> <block>` (bare, `replace`, `strict`; `hollow` lays the faces and clears the inside; `outline` lays the faces; `keep` and `replace <filter>` may leave what a cell held), and `clone <box> <pos>` in one dimension (its copy is what the source holds; `masked` and `filtered` may leave what a cell held; `move` clears the source). The target is a name — `{{pos:…}}`, `{{box:…}}`, two `{{pos:…}}` for a box's corners — or `~x ~y ~z` with whole numbers on a line `execute positioned {{pos:<anchor>}} run …`. The block is a literal state (`minecraft:oak_door[open=true]`) with no data.

**What the story leans on.** A write is dated by the `run` that reaches it, and leaned on only where it is certain:

- the line is the write alone, or the write after `execute positioned {{pos:…}} run`, with no `return` on an earlier line, and it is no macro line;
- its function is the one a `run` with no `audience` and no `in` (or `audience: party`) names, or one such a function calls with a plain `function {{own:…}}` line;
- the `run` stands in a bundle the party cannot skip: an objective's or a quest's completion on its path, a consequence it is forced through.

Such a write is the story's: everything after its step stands on it. Every other write — behind a guard, after a `return`, in a function a schedule, a tag, an advancement or an enchantment calls, in a trap's payload or a shop's offer — is taken to have happened or not, whichever is worse for the claim in hand: it may wall a way, it never opens one, and it is never floor. A way, a floor or a door the story needs and only such a line provides is refused by the code that names the claim (`DW0317`, `DW0546`, `DW0311`), with the line: date the write, by making the line certain or by moving its condition to the `run` effect's `when`.

**A frame, for a write the engine cannot place.** A line whose place is computed when it runs (`execute as @a at @s run setblock ~ ~-1 ~ …`, `~` or `^` with no named point before it, a macro argument) or whose block a macro argument decides is admitted once its function has a frame in the quests document: `frames: [{ "function": "<path>", "within": [ { "region": {…} } or { "place": "area/…" }, … ], "lays": ["<block>", …] }]`. `within` names every place the function's computed writes land in; `lays` names the blocks a line whose block is not literal may lay, and is needed only for such a line. Inside the frame every proof assumes the worst: no route walks through it or stands on it (`DW0311` names the frame), a shut way inside it is no longer shut (`DW1011`), and every block it lays may stand in every cell of it (`DW1047` beside a reader). A frame is the author's word: nothing proves the writes stay inside it, and the build prints it as unproven. One frame per function (`DW1172`); a frame whose function holds no such line is `DW1173`. A `summon` at a computed place in the same function is bounded by the same frame: the body may be made in any cell of it, and a striking body (an arrow) only where the whole frame lies in a volume the content deals (`DW1174` otherwise). Keep a frame off every way the story walks and every door it keeps shut; a write the story must lean on is written with a named place, where it is read exactly.

**What stays refused.** `destroy` (it drops what it breaks as items), a block with data (`minecraft:chest{…}`: a container's contents are a `loot[]` fill, a sign's text a `signs[]` entry), a target computed when the line runs or a macro block in a function with no frame, a `clone` from a computed place (framed or not), a clone across dimensions, `place` and `fillbiome` are `DW1149`; a command block or a structure block is `DW0731`, as in a piece. At the build: a `fill` or a `clone` of more than 32,768 cells is `DW1176` (split it); a write over a block the engine places and keeps — a trap's hardware, a timed gate, a bonfire's rest object, a press block — is `DW1150`; a `clone` whose source may hold a block that carries data is `DW1149`.

The build holds every column a line writes loaded for the session, and prints the `world-write binding:` line and `validation/world-writes.json`: every write clause, read, bounded or unreached, with the reason and the root it is dated at.

**What a written block does by itself.** A written water source runs as the game runs it — down without limit, to the sides to its decay range — and every cell it may reach is impassable and no floor from the step its line fires; a line that later clears the source dries them again. A written sand or gravel block over air may fall to the first cell it cannot enter, and a block whose support a write may take may be gone. A door, trapdoor or fence gate a line lays with `open=true` stays open and is a way; a lamp laid lit may be lit or not. Keep what a written block may do off every way the story walks, as a frame is kept.

### A hazard the content deals

A lethal volume declared with `"dealt_by": "content"` is a hazard every proof treats as the engine's own — no route crosses it, no post stands in it, what shows it is judged — but the engine kills nobody in it: each tick it tags every member inside, and the content's own line does the harm. Aim at those members by name, `execute as {{caught:lethal/<id>}} run damage @s <amount> [<type>]`, with one of the types the `damage` effect offers (`minecraft:on_fire`, `minecraft:magic`, …), from a function that schedules itself for as long as the hazard should burn; a striking body (an arrow, a bolt) may be made only at a named place inside the volume. A volume the content deals in which no line harms is `DW1175`; `{{caught:…}}` of a volume the engine deals is `DW1146`.

### What a line cannot do yet

These are refused or not read, and the story's own surface does them: a member moved alone, or the party, an NPC or an actor moved by a line (`teleport`, `move-npc`, `move-actor`); a story item handed with components (`give-item`); a `fill … replace` whose filter is read only by its id where one block can stand in the cell; a place the party must stand under water a line lays — the cells a dated line fills are swum and never floor, and only a later line that clears them makes them floor again; water that spreads past the walls that hold it, read as a way — every cell a written source may flow to is wall and no floor to a walk from the step its line fires, never swum, until a later line clears the very box that laid the source, so a task there waits for that line (`DW0850` while it stands); and a lily pad or frogspawn a member may hold, from a kit, a loot table or a `give` dated or not, which a member may set on any water from world load on, so the cell over every water cell is wall to a walk and a swimmer cannot surface there (`DW0311` where the party swims). Water a dated line lays inside walls is swum: a story that raises it to a ledge carries the party up, and a line that later clears a flood uncovers what its flow covered. A flow is dated by the write it flows from: water raised in one place and flooded in another at the same step each lapse with their own source. A block a `when` step waits on — a lever, a plate, a target — must stand where the party walks to, on the way into that step.

## Conditions: how content reaches the story

A **condition** is a declared test the story reads: one entry of the stage-5 document's `conditions[]`, `{id: "condition/<kebab>", subject: "party" | "player", test: ["<clause>", …], note?}`. Each clause is one conditional clause of the game's own `execute`, beginning `if` or `unless`, written as the game writes it, with names where a place, a body or a story variable stands; the condition holds while every clause holds. A `party` condition is one value for the whole party; a `player` condition is one value per member, tested as that member where they stand. The engine keeps each condition as a score, rewritten at the start of every tick, and three things read it by id:

- **a gate**: `requires_conditions: ["condition/<id>"]` beside `requires_flags`, `forbids_flags` and `requires_state`, wherever those stand;
- **an objective**: `{"type": "when", "condition": "condition/<id>", …}` completes while its condition holds;
- **a trigger**: `{"on": {"on": "when", "condition": "condition/<id>"}}` fires when its condition turns true.

A function reads one with `{{score:condition/<id>}}`. Take every name in a clause from `delvec names`.

**What the engine reads in a clause.** Four forms are read; every other clause is **opaque**, shipped and tested by the game, and read by no proof.

| Reading | The form | What the engine proves of it |
|---|---|---|
| `story` | `if score {{score:flag/<id>}} matches 1` (`unless` for a flag not set); `if score {{score:state/<id>}} matches <range>` (`N`, `N..`, `..N`, `N..M`, and `unless` of `N`, `N..` or `..N`; `unless` of `N..M` is opaque) | that it holds where the story needs it, exactly as the same flags and comparisons written in a gate |
| `place` | `if entity @a[{{within:<place>}}]`, or `@s[…]` in a `player` condition, with no other argument | that a member's body can stand in the box and the party gets there |
| `holding` | `if items entity @a container.* <item>` or `… weapon.mainhand <item>`, `@s` in a `player` condition, one bare item id | that something on the path hands the party the item |
| `entry` | `if block {{pos:<anchor>}} <id>[<property>=<value>]`, one bare id with exactly one property (`unless` where the property has two values): a lever thrown, a plate stood on, a target hit | that the cell holds that block as the piece is built, that nothing the engine or the content writes — nor any frame, flow or body — may ever reach the cell, and that a member can set the value: a lever or a button pressed from a cell the party walks to on the way, a plate stood on, a target shot from 4 to 40 blocks with a bow and arrows in hand by then |

A condition whose every clause is a `story` clause is **story-only**; one with no opaque clause is **derived**; any other is **opaque**.

**A lever, a plate, a target.** Put the block in the piece at a point anchor and read it by name: `delvec names` prints, on that anchor's row, the clause ready to copy (`if block {{pos:anchor/lever-a}} minecraft:lever[powered=true]` — thrown by hand, stays). Nothing joins the block to what it opens: a `when` objective waits on the condition and its completion runs what opens the way. A lever's value stays once set, so a condition may ask several levers at once; a plate holds only while a body stands on it and a target's power lapses eight ticks after the hit, so a condition may ask one plate, at most one target and the places one body can stand in together, never two plates apart (`DW0850`); a target asked beside a place is shot from that place, between 4 and 40 blocks of it along a clear arc. Keep every write and every frame off the block's cell, and no water may run into it: a cell something else may write is no entry, and an objective that waits on it is `DW1157`, naming the write.

**A target asked for full power owes arrows.** The engine proves that a full-drawn arrow's arc reaches the target, not that an arrow lands where the value asked is set: the game scatters every arrow, and a target reads its power from how far the hit lands from the centre of the face it lands on — 15 only within a thirtieth of a block of it. So a `power=15` clause is a chance per arrow that falls with the distance, and the engine does not count arrows: it refuses a target only where no bow and arrows are in hand by the step (`DW1090`). Hand the party enough for the distance the shot is made from — the stance the engine fixes, which `critical-path.json` names on the row, is the nearest cell 4 or more blocks off with a clear arc. Per arrow, aimed at the face centre on the low arc, the chance of power 15 is 54 % at 4 blocks, 39 % at 5, 29 % at 6, 18 % at 8, 12 % at 10, 9 % at 12 and 5 % at 16; the arrows that leave one hit in a hundred thousand unmade are 15, 24, 34, 58, 88, 124 and 215. The validation bot looses up to 20 arrows for one hit, so a target asked for full power from more than 4 blocks off may stop its run short of the step. The figures are the arc model of `docs/reference/vehicles-animals-and-targets.md` §14 flown 200,000 times per distance with the record's spread (each component of the look moved by a triangular draw of half-width 0.0172275), level shots; the small-angle estimate — each face axis within a thirtieth of a block with chance `1 − (1 − a)²`, `a` the thirtieth over the spread times the distance — gives 54 % at 4 and 18 % at 8. Another value of `power` is as narrow a band of where the hit lands.

**Where each may stand.** A gate leans only on a story-only condition: its terms are the gate's own. An objective must be completable, so a `when` objective waits only on a derived condition, and an objective's gate requires only story-only ones. A trigger, an effect, a dialogue option, a cast placement, a shop offer, a trap, a loop, a lethal volume, a pulse, a guided place or the respawn wait may stand on any condition: one no proof leans on is read at its worst — never open where the story needs the thing to happen, always open where it needs it not to. A `when` trigger over a story-only condition is a **consequence** (it fires by itself wherever its terms hold); over a derived one with a place, a held item or a census, an **act** the party performs; over an opaque one, **free**, which the story never waits on — unless a play states it (*Plays*, below), which makes it **stated**: a `when` objective may then wait on it and a `when` trigger over it is an act. A gate never leans on a stated condition.

**A script's own score.** A score nothing has written is false to every `if` and true to every `unless`. So a condition over a score a campaign's function keeps is false until the function first writes it, and the function should create its objective (`scoreboard objectives add`) before anything reads it.

**What is refused, and the repair.**

| A condition that | Code | Repair |
|---|---|---|
| has an id that is not `condition/<kebab>`, repeats one, or has no clause | `DW1153` | name it once, and give it a clause |
| holds a clause that does not parse at a function's level, or holds `$(` | `DW1147` | write a clause the game parses, with the value itself |
| names an id the game and the campaign lack | `DW1148` | name a registered id, or ship the file |
| holds a name that does not resolve, or reads `{{score:condition/…}}` | `DW1146` | take the name from `delvec names`; read the other condition's flags and data instead |
| holds two clauses in one string, a modifier (`as`, `at`, `positioned`, `store`, …), a `run`, or `if function` | `DW1154` | one test per entry of `test`; let a script keep a score and test the score |
| is `party` and reads `@s`, `~`/`^`, `@p`, `@n`, a sorted limit, `distance=` or `dx=` with no `x=` | `DW1155` | name the place, anchor the selector with `x=`, `y=`, `z=`, or declare it `player` |
| reads a flag by a range other than `matches 1` | `DW1158` | `if … matches 1` for set, `unless … matches 1` for not set |
| is read by nothing — no gate, no `when`, no function | `DW1156` | gate something on it, or remove it |
| is what a `when` objective waits on and is opaque with no play stating it, or is required by an objective's gate and is not story-only | `DW1157` | rewrite the clause in a read form; state the play that brings it about; or let a trigger set a flag when it comes true and gate on that flag |
| reads a `player` datum while it is `party`, or is a `player` condition required where no member acts | `DW0503` | declare the subject that has the value |
| cannot hold together with itself or with the gate that requires it | `DW0847` | make the terms agree |

What the story must be able to finish rests on flags, data, places and held things; a script's own score drives only what the story can do without.

## Plays: what a script does when a player does something

A **play** states what the campaign's own content does: what a player does, in the inputs the game takes from a player, and the condition that then holds. It is one entry of the stage-5 document's `plays[]`:

```
{"id": "play/<kebab>", "given"?: <gate>, "steps": [<step>, …], "then": {"condition": "condition/<id>"}, "within": <ticks>, "note"?: "…"}
```

`given` is a gate like any other (`requires_flags`, `forbids_flags`, `requires_state`, `requires_conditions`), read for the whole party; absent, the play may be performed from the story's first state. `then` names the condition the play leaves true, at most `within` ticks after its last step. A play emits nothing: what answers is the campaign's own content.

**When to write one.** Where a task or a flag the story needs rests on what a script does — a `when` objective, or a `when` trigger whose flag a task reads, waiting on an opaque condition — state the play that brings the condition about. Take every place, body and item from `delvec names` and the documents.

**The fourteen inputs.** A step is `{"do": <kind>, …}`, one input each:

| `do` | Fields | The input |
|---|---|---|
| `go` | `to`: a place | walk, or ride, to it |
| `look` | `at`: a place or a body | turn to it |
| `hold` | `item` | take the stack in the main hand |
| `use-item` | `item`, `for?`: ticks | use it in the air, held `for` ticks (a drawn bow, food) |
| `use-block` | `at`: a place, `with?`: an item | right-click a block |
| `use-body` | `body`, `with?` | right-click a body |
| `strike-body` | `body`, `with?` | hit a body |
| `mount` | `vehicle` | board it |
| `dismount` | | leave the seat |
| `sneak` | `held`: `true` or `false` | crouch, or stand up |
| `jump` | | jump where the body stands |
| `drop` | `item`, `all?` | drop one, or the whole stack |
| `wait` | `ticks` | let the game run |
| `answer` | `confirm`: a `confirm/<id>`, `says`: `yes` or `no` | answer the question the act before it asked; a question nobody asked fails the step |

A place is an `anchor/`, `area/` or `node/` id; a body an `npc/`, `actor/` or `wave/` id. `with` is what the main hand holds for the act; absent, the hand is empty. Every act walks to a stance of its own from where the step before left the body; a play ends on foot. A door, trapdoor or fence gate the play presses is opened by its presses alone: the walk stops in front of it and goes through it only where nothing else leads to a step, which the build's `play leaves:` line names. A blow on a block, breaking and placing are not inputs: in a delve the mode refuses them before the block is asked (*Record: a blow on a block*).

**Performed and granted.** A step is performed unless it says `"granted": true`: a `go`, or an act that states `yields`, whose result is then applied by command and never made. Use it for what takes skill, luck or a creature's behaviour. An act may state `yields`, a stack it leaves in the party's hands; a later step may use it.

**What the build proves, and what it takes on your word.** On every exported path that performs the play, in front of the step that waits on its condition: the `given` holds there; every walk and ride is a route; every act's click reaches its target first from a stance the party reaches (an NPC's dialogue box, an actor's answer box or a block in the way is refused, except an answer box that steps aside for the use a gathered `collect` open there is owed); every item named is in the party's hands. It takes on your word that the condition then holds within `within` ticks, that a `yields` it cannot read is yielded, and that a granted step can be done. That word is a **premise**, and a trial tests it (below). The build counts each premise's state (`premises: N stated — t tried, x red, u untried`), and the staging gate refuses a build that holds an untried or a red one.

**What is refused, and the repair.**

| A play that | Code | Repair |
|---|---|---|
| has an id that is not `play/<kebab>` or repeats one, no step, or `within` below 1 | `DW1159` | name it once, give it a step and a tick |
| has a step with a field its kind does not take or without one it needs, `granted` on a kind with no result or an act with no `yields`, `yields` on no act, a `mount` while mounted, a `dismount` with nothing mounted, an end in the saddle, a `sneak` released that was not held, or a use holding a lily pad or frogspawn | `DW1160` | write the input as the game takes it |
| leaves true a condition the engine reads itself | `DW1163` | delete the play: the engine needs no word for it |
| no exported path performs | `DW1161` | let a task or a trigger the story needs wait on its condition, or open its `given` where that step is |
| acts on a target its click does not reach first | `DW1162` | move what stands in the way, or the target |
| names an id nothing declares | `DW0112` | take it from `delvec names` |
| is given a `player` condition | `DW0503` | gate on what holds for the party |
| leaves a step waiting with no performable play, or names an item nothing hands the party | `DW0204` | open the `given` there, or supply the item before the step |
| walks a leg no route proves | `DW0311` and its family | open a way, or name a place the party reaches |

## Record: what each row of the component table rests on

`crates/delvec/data/item-components-1.21.11.tsv` classes the components of the pinned `data_component_type` registry (104 entries, `registries/data.min.json` of misode/mcmeta `1.21.11-summary`, sha256 `7efb184902cfef62b431bc9826ebcbcde2c23746e5624326ffcf922e15cf28f9`); a component with no row is `any`. 23 rows are entered, all `none`; 81 components are `any`.

**Read site** (U5, for these rows): the methods of the pinned server jar (sha256 `f83b8e093865806f931c7e34aae41b177d4c076335263dd124c75d6d65dd1726`) whose bytecode loads the component's `DataComponents` field, named through the pinned server mappings (sha1 `5621e9253f05fd57872bbe7f8ddf5f9a7d525955`), read by `tools/maintenance/read-component-readers.py` at the revision that adds this page (7,163 classes read; 102 of the 104 components have a reader; the output's sha256 is `ff21cb90a8b1b4b9af56ad1c72ec22c6152d2426db11ba6e48bb44bd6e8a0d0e`). A component is `none` when every reader shows, sounds, names or tunes a blow, and none moves, keeps alive, hands over or places anything a proof reads. `Items.<clinit>` and `Item$Properties.*` are the vanilla items' own defaults and are not listed. Every row agrees with the class spec-0144 §7 assigns it.

| Component | Readers in the pinned server jar | What they do |
|---|---|---|
| `banner_patterns` | `BannerBlockEntity.applyImplicitComponents`, `BannerBlockEntity.collectImplicitComponents`, `BannerDuplicateRecipe.assemble`, `BannerDuplicateRecipe.getRemainingItems`, `BannerDuplicateRecipe.matches`, `BlockLootSubProvider.createBannerDrop`, `CauldronInteraction.bannerInteraction`, `EntityEquipmentPredicate.captainPredicate`, `ItemStack.addDetailsToTooltip`, `LoomMenu.setupResultSlot`, `LoomMenu.slotsChanged`, `Raid.getOminousBannerInstance`, `SetBannerPatternFunction.run`, `ShieldDecorationRecipe.assemble`, `ShieldDecorationRecipe.matches` | the banner's and shield's drawing, the loom and the banner recipes, a placed banner's block entity (placing is a write of Space, refused to an adventure-mode player); nothing a proof reads |
| `base_color` | `ShieldDecorationRecipe.assemble`, `ShieldItem.getName` | a shield's name and its decoration recipe |
| `break_sound` | `LivingEntity.breakItem` | the sound `LivingEntity.breakItem` plays |
| `custom_data` | `ConversionType.<clinit>`, `CopyCustomDataFunction.lambda$run$3`, `CopyCustomDataFunction.run`, `Entity.applyImplicitComponent`, `Entity.applyImplicitComponents`, `Entity.get`, `NbtPredicate.matches`, `SetCustomDataFunction.run` | `NbtPredicate.matches`, the `custom_data` loot functions and an entity's components when it is made from the stack |
| `custom_model_data` | `SetCustomModelDataFunction.run` | the `set_custom_model_data` loot function; the client's model selection |
| `damage_resistant` | `ItemStack.canBeHurtBy` | `ItemStack.canBeHurtBy`: which damage the dropped item entity survives |
| `dyed_color` | `CauldronInteraction.dyedItemIteration`, `DyedItemColor.applyDyes`, `DyedItemColor.getOrDefault`, `ItemStack.addDetailsToTooltip` | the stack's tooltip and colour, and a cauldron washing the dye off the stack |
| `enchantable` | `EnchantmentHelper.getEnchantmentCost`, `EnchantmentHelper.selectEnchantment`, `ItemStack.isEnchantable` | the enchanting table's and the anvil's enchantability arithmetic |
| `enchantment_glint_override` | `ItemStack.hasFoil` | `ItemStack.hasFoil`, the glint |
| `item_model` | none | the client's model; on the server only the item's default components |
| `item_name` | `BlockLootSubProvider.createBannerDrop`, `EntityEquipmentPredicate.captainPredicate`, `Item.getName`, `Raid.getOminousBannerInstance`, `SetNameFunction$Target.component`, `VillagerTrades$TreasureMapForEmeralds.getOffer` | `Item.getName`, the stack's displayed name |
| `lore` | `ItemStack.addDetailsToTooltip`, `SetLoreFunction.run` | the stack's tooltip lines |
| `minimum_attack_charge` | `Player.cannotAttackWithItem` | `Player.cannotAttackWithItem`: a blow below the charge is not dealt; the engine's time-to-kill counts only fully charged blows (`compiler::combat`), so no swing it counts is removed |
| `profile` | `FillPlayerHead.run`, `ItemStack.addDetailsToTooltip`, `Mannequin.applyImplicitComponent`, `Mannequin.applyImplicitComponents`, `Mannequin.get`, `PlayerHeadItem.getName`, `SkullBlockEntity.applyImplicitComponents`, `SkullBlockEntity.collectImplicitComponents`, `VanillaBlockLoot.lambda$generate$209` | a head's displayed name and skin, and the profile a placed skull or a mannequin made from the stack takes (placing and summoning are writes of Space and Bodies, refused) |
| `rarity` | `BlockLootSubProvider.createBannerDrop`, `ItemStack.getRarity`, `Raid.getOminousBannerInstance` | `ItemStack.getRarity`, the name's colour |
| `repair_cost` | `AnvilMenu.createResult`, `GrindstoneMenu.removeNonCursesFrom` | the anvil's and the grindstone's repair cost |
| `swing_animation` | `ItemStack.getSwingAnimation` | `ItemStack.getSwingAnimation`, the arm's swing |
| `tooltip_display` | `BlockLootSubProvider.createBannerDrop`, `BundleItem.getTooltipImage`, `ChargedProjectiles.addProjectileTooltip`, `ItemStack.getTooltipLines`, `Raid.getOminousBannerInstance`, `ToggleTooltips.run` | the tooltip lines hidden and shown |
| `tooltip_style` | none | no reader in the server jar: the client's tooltip sprite |
| `trim` | `ItemStack.addDetailsToTooltip`, `SmithingTrimRecipe.applyTrim`, `SpawnArmorTrimsCommand.spawnArmorTrims`, `TrimPredicate.componentType`, `VanillaEquipmentLoot.trialChamberEquipment` | the armour's drawn trim and the smithing trim recipe |
| `unbreakable` | `ItemStack.addDetailsToTooltip`, `ItemStack.isDamageableItem` | `ItemStack.isDamageableItem`: the stack loses no durability |
| `use_cooldown` | `ItemCooldowns.getCooldownGroup`, `ItemStack.applyAfterUseComponentSideEffects` | the cooldown group and the cooldown a use starts |
| `weapon` | `ItemStack.hurtEnemy`, `ItemStack.postHurtEnemy`, `LivingEntity.getSecondsToDisableBlocking`, `ToolMaterial.applySwordProperties`, `ToolMaterial.applyToolProperties` | `ItemStack.hurtEnemy` / `postHurtEnemy` (the durability a hit costs) and `LivingEntity.getSecondsToDisableBlocking` |

## Record: what each row of the enchantment-effect table rests on

`crates/delvec/data/enchantment-effects-1.21.11.tsv` (spec-0144 §6) classes the entries of four pinned registries an authored enchantment can carry: `enchantment_effect_component_type` (31), `enchantment_entity_effect_type` (15), `enchantment_location_based_effect_type` (16) and `attribute` (35), from `registries/data.min.json` of misode/mcmeta `1.21.11-summary`. An entry with no row is `any`. A row whose fourth column names a registry holds entries of it and writes nothing itself: the entry takes the most adverse class of what it holds. `location_changed` holds location-based effects, not entity effects; an entity effect registered as a location-based one runs its `apply` from `EnchantmentEntityEffect.onChangedBlock`, a default method whose bytecode is one call of `apply`, which is why a location-based row's read site is the class's `apply`. `change_item_damage` and the `item_damage` component change a stack's durability, which no proof models (as the `weapon` component's own durability cost). An effect's discriminator is `type`, the default key of `Codec.dispatch` in the bundled `datafixerupper-9.0.19.jar` (`EnchantmentEntityEffect.<clinit>` and `EnchantmentLocationBasedEffect.<clinit>` call its two-argument form, which loads the string `type`; read with `javap -p -c`). Each row below states its class, its read site and what it does (U5, for these rows).

<!-- read-enchantment-effects: begin -->

Read by `tools/maintenance/read-enchantment-effects.py` against the pinned server jar (sha256 `f83b8e093865806f931c7e34aae41b177d4c076335263dd124c75d6d65dd1726`, its inner `server-1.21.11.jar`), named through the server mappings (sha1 `5621e9253f05fd57872bbe7f8ddf5f9a7d525955`), with `javap -p -c`, over the registries of `registries/data.min.json` (sha256 `7efb184902cfef62b431bc9826ebcbcde2c23746e5624326ffcf922e15cf28f9`). 38 of 97 entries classed by a row; the other 59 are `any`. For an effect row of class `none`, its class makes none of the 14 write calls (`AttributeMap.addTransientAttributeModifiers`, `Entity.addDeltaMovement`, `Entity.hurtServer`, `Entity.igniteForSeconds`, `Entity.push`, `Entity.setDeltaMovement`, `EntityType.spawn`, `Level.setBlock`, `Level.setBlockAndUpdate`, `LivingEntity.addEffect`, `Player.causeFoodExhaustion`, `ServerFunctionManager.execute`, `ServerLevel.explode`, `ServerScoreboard.addPlayerToTeam`); for a component or attribute row, the readers are every method whose bytecode loads its field.

An advancement's `rewards.function` and an enchantment's `run_function` call a function: `AdvancementRewards.lambda$grant$2` and `RunFunction.apply` call `ServerFunctionManager.execute`. The JSON field names the engine reads are string constants of the codecs that read them: `Advancement` `parent`, `criteria`, `rewards`; `Criterion` `trigger`, `conditions`; `AdvancementRewards` `function`, `loot`, `recipes`, `experience`; `LootItemCondition` `condition`; `ConditionReference` `name`; `Enchantment` `effects`, `exclusive_set`; `Enchantment$EnchantmentDefinition` `supported_items`, `primary_items`; `ConditionalEffect` `effect`, `requirements`; `TargetedConditionalEffect` `effect`, `requirements`; `AllOf` `effects`; `RunFunction` `function`; `EnchantmentAttributeEffect` `attribute`; `TagFile` `values`; `TagEntry` `id`.

| Row | Class | Read site | Calls or readers | What it does |
|-----|-------|-----------|------------------|--------------|
| `attribute` `attack_damage` | `none` | readers | `AbstractNautilus.createAttributes`, `Allay.createAttributes`, `Axolotl.createAttributes`, `Bee.createAttributes`, `Bee.doHurtTarget`, `Blaze.createAttributes`, `Breeze.createAttributes`, `Cat.createAttributes`, `ChargeAttack.dealDamageToTarget`, `Creaking.createAttributes`, `Dolphin.createAttributes`, `ElderGuardian.createAttributes`, `EnderMan.createAttributes`, `Endermite.createAttributes`, `Fox.createAttributes`, `Frog.createAttributes`, `Giant.createAttributes`, `Goat.ageBoundaryReached`, `Goat.createAttributes`, `Guardian.createAttributes`, `Hoglin.ageBoundaryReached`, `Hoglin.createAttributes`, `HoglinBase.hurtAndThrowTarget`, `IronGolem.createAttributes`, `IronGolem.getAttackDamage`, `Item$Properties.spear`, `ItemAttributeModifiers$Display$Default.apply`, `KineticWeapon.damageEntities`, `MaceItem.createAttributes`, `Mob.compareWeapons`, `Mob.doHurtTarget`, `MobEffects.<clinit>`, `Monster.createMonsterAttributes`, `Ocelot.createAttributes`, `Panda.createAttributes`, `Parrot.createAttributes`, `Phantom.updatePhantomSizeInfo`, `PiercingWeapon.attack`, `Piglin.createAttributes`, `PiglinBrute.createAttributes`, `Pillager.createAttributes`, `Player.attack`, `Player.createAttributes`, `PolarBear.createAttributes`, `Rabbit.createAttributes`, `Rabbit.setVariant`, `RamTarget.tick`, `Ravager.createAttributes`, `Silverfish.createAttributes`, `Slime.getAttackDamage`, `Slime.setSize`, `ToolMaterial.createSwordAttributes`, `ToolMaterial.createToolAttributes`, `TridentItem.createAttributes`, `Vex.createAttributes`, `Vindicator.createAttributes`, `Warden.createAttributes`, `WitherSkeleton.finalizeSpawn`, `Wolf.createAttributes`, `Zoglin.createAttributes`, `Zoglin.setBaby`, `Zombie.createAttributes`, `ZombifiedPiglin.createAttributes` | the damage a blow deals |
| `attribute` `attack_knockback` | `none` | readers | `Hoglin.createAttributes`, `HoglinBase.throwTarget`, `LivingEntity.createLivingAttributes`, `LivingEntity.getKnockback`, `Ravager.createAttributes`, `Warden.createAttributes`, `Zoglin.createAttributes` | the knockback a blow deals |
| `attribute` `attack_speed` | `none` | readers | `Item$Properties.spear`, `ItemAttributeModifiers$Display$Default.apply`, `MaceItem.createAttributes`, `MobEffects.<clinit>`, `Player.createAttributes`, `Player.getCurrentItemAttackStrengthDelay`, `ToolMaterial.createSwordAttributes`, `ToolMaterial.createToolAttributes`, `TridentItem.createAttributes` | how soon a blow recharges |
| `attribute` `luck` | `none` | readers | `MobEffects.<clinit>`, `Player.createAttributes`, `Player.getLuck` | the luck a loot roll and a catch read (the engine writes no `quality` or `bonus_rolls`) |
| `attribute` `sweeping_damage_ratio` | `none` | readers | `Enchantments.bootstrap`, `Player.createAttributes`, `Player.doSweepAttack` | the damage a sweep deals to the bodies beside the target |
| `enchantment_effect_component_type` `ammo_use` | `none` | readers | `Enchantment.modifyAmmoCount`, `Enchantments.bootstrap` | the ammunition a shot uses |
| `enchantment_effect_component_type` `armor_effectiveness` | `none` | readers | `Enchantment.modifyArmorEffectivness`, `Enchantments.bootstrap` | how much of a victim's armour a blow ignores, in the damage arithmetic |
| `enchantment_effect_component_type` `attributes` | `none` | readers | `EnchantmentHelper.lambda$forEachModifier$30`, `EnchantmentHelper.lambda$forEachModifier$32`, `Enchantments.bootstrap` | the attribute modifiers the item applies while equipped; judged by the attribute each changes |
| `enchantment_effect_component_type` `block_experience` | `none` | readers | `Enchantment.modifyBlockExperience`, `Enchantments.bootstrap` | the experience a broken block drops (breaking is refused to an adventure-mode player) |
| `enchantment_effect_component_type` `crossbow_charge_time` | `none` | readers | `Enchantment.modifyCrossbowChargeTime`, `Enchantments.bootstrap` | a crossbow's charge time |
| `enchantment_effect_component_type` `crossbow_charging_sounds` | `none` | readers | `CrossbowItem.getChargingSounds`, `Enchantments.bootstrap` | a crossbow's charging sounds |
| `enchantment_effect_component_type` `damage` | `none` | readers | `Enchantment.modifyDamage`, `Enchantments.bootstrap` | the damage a blow deals |
| `enchantment_effect_component_type` `hit_block` | `none` | readers | `Enchantment.onHitBlock`, `Enchantments.bootstrap` | the effects run when a projectile or a blow hits a block; it holds entity effects, judged by theirs |
| `enchantment_effect_component_type` `item_damage` | `none` | readers | `Enchantment.modifyDurabilityChange`, `Enchantments.bootstrap` | the durability a use costs (the proofs model no durability, as the `weapon` component) |
| `enchantment_effect_component_type` `knockback` | `none` | readers | `Enchantment.modifyKnockback`, `Enchantments.bootstrap` | the knockback a blow deals |
| `enchantment_effect_component_type` `location_changed` | `none` | readers | `Enchantment.runLocationChangedEffects`, `Enchantments.bootstrap` | the effects run when the wearer moves; it holds location-based effects, judged by theirs |
| `enchantment_effect_component_type` `mob_experience` | `none` | readers | `Enchantment.modifyMobExperience` | the experience a killed mob drops |
| `enchantment_effect_component_type` `post_attack` | `none` | readers | `Enchantment.doPostAttack`, `Enchantments.bootstrap` | the effects run after a blow lands; it holds entity effects, judged by theirs |
| `enchantment_effect_component_type` `post_piercing_attack` | `none` | readers | `Enchantment.doLunge`, `Enchantments.bootstrap` | the effects run after a piercing blow; it holds entity effects, judged by theirs |
| `enchantment_effect_component_type` `projectile_count` | `none` | readers | `Enchantment.modifyProjectileCount`, `Enchantments.bootstrap` | how many projectiles a shot fires |
| `enchantment_effect_component_type` `projectile_piercing` | `none` | readers | `Enchantment.modifyPiercingCount`, `Enchantments.bootstrap` | how many bodies a projectile passes |
| `enchantment_effect_component_type` `projectile_spawned` | `none` | readers | `Enchantment.onProjectileSpawned`, `Enchantments.bootstrap` | the effects run on a projectile when it is fired; it holds entity effects, judged by theirs |
| `enchantment_effect_component_type` `projectile_spread` | `none` | readers | `Enchantment.modifyProjectileSpread`, `Enchantments.bootstrap` | the spread of a shot |
| `enchantment_effect_component_type` `repair_with_xp` | `none` | readers | `Enchantment.modifyDurabilityToRepairFromXp`, `Enchantments.bootstrap`, `ExperienceOrb.repairPlayerItems` | the durability picked-up experience repairs |
| `enchantment_effect_component_type` `smash_damage_per_fallen_block` | `none` | readers | `Enchantment.modifyFallBasedDamage`, `Enchantments.bootstrap` | a mace's damage per block fallen |
| `enchantment_effect_component_type` `tick` | `none` | readers | `Enchantment.tick`, `Enchantments.bootstrap` | the effects run each tick the item is worn or held; it holds entity effects, judged by theirs |
| `enchantment_effect_component_type` `trident_return_acceleration` | `none` | readers | `Enchantment.modifyTridentReturnToOwnerAcceleration`, `Enchantments.bootstrap` | how fast a loyal trident returns |
| `enchantment_effect_component_type` `trident_sound` | `none` | readers | `Enchantments.bootstrap`, `TridentItem.releaseUsing` | the sound a thrown trident plays |
| `enchantment_entity_effect_type` `all_of` | `none` | `AllOf$EntityEffects.apply` | `EnchantmentEntityEffect.apply` | calls each held effect's own: what it does is what they do |
| `enchantment_entity_effect_type` `change_item_damage` | `none` | `ChangeItemDamage.apply` | `DataComponentHolder.has`, `EnchantedItemInUse.itemStack`, `EnchantedItemInUse.onBreak`, `EnchantedItemInUse.owner`, `ItemStack.hurtAndBreak`, `LevelBasedValue.calculate` | none of the write calls |
| `enchantment_entity_effect_type` `play_sound` | `none` | `PlaySoundEffect.apply` | `Entity.getRandom`, `Entity.getSoundSource`, `Entity.isSilent`, `Level.playSound`, `SampledFloat.sample` | none of the write calls |
| `enchantment_entity_effect_type` `run_function` | `call` | `RunFunction.apply` | `CommandSourceStack.withEntity`, `CommandSourceStack.withLevel`, `CommandSourceStack.withPermission`, `CommandSourceStack.withPosition`, `CommandSourceStack.withRotation`, `CommandSourceStack.withSuppressedOutput`, `Entity.getRotationVector`, `Logger.error`, `MinecraftServer.createCommandSourceStack`, `MinecraftServer.getFunctions`, `ServerFunctionManager.execute`, `ServerFunctionManager.get`, `ServerLevel.getServer` | runs the named function: `ServerFunctionManager.execute` |
| `enchantment_entity_effect_type` `spawn_particles` | `none` | `SpawnParticlesEffect.apply` | `Entity.getBbHeight`, `Entity.getBbWidth`, `Entity.getKnownMovement`, `Entity.getRandom`, `SampledFloat.sample`, `ServerLevel.sendParticles`, `SpawnParticlesEffect$PositionSource.getCoordinate`, `SpawnParticlesEffect$VelocitySource.getVelocity` | none of the write calls |
| `enchantment_location_based_effect_type` `all_of` | `none` | `AllOf$LocationBasedEffects.onChangedBlock`, `AllOf$LocationBasedEffects.onDeactivated` | `EnchantmentLocationBasedEffect.onChangedBlock`, `EnchantmentLocationBasedEffect.onDeactivated` | calls each held effect's own: what it does is what they do |
| `enchantment_location_based_effect_type` `change_item_damage` | `none` | `ChangeItemDamage.apply` | `DataComponentHolder.has`, `EnchantedItemInUse.itemStack`, `EnchantedItemInUse.onBreak`, `EnchantedItemInUse.owner`, `ItemStack.hurtAndBreak`, `LevelBasedValue.calculate` | none of the write calls |
| `enchantment_location_based_effect_type` `play_sound` | `none` | `PlaySoundEffect.apply` | `Entity.getRandom`, `Entity.getSoundSource`, `Entity.isSilent`, `Level.playSound`, `SampledFloat.sample` | none of the write calls |
| `enchantment_location_based_effect_type` `run_function` | `call` | `RunFunction.apply` | `CommandSourceStack.withEntity`, `CommandSourceStack.withLevel`, `CommandSourceStack.withPermission`, `CommandSourceStack.withPosition`, `CommandSourceStack.withRotation`, `CommandSourceStack.withSuppressedOutput`, `Entity.getRotationVector`, `Logger.error`, `MinecraftServer.createCommandSourceStack`, `MinecraftServer.getFunctions`, `ServerFunctionManager.execute`, `ServerFunctionManager.get`, `ServerLevel.getServer` | runs the named function: `ServerFunctionManager.execute` |
| `enchantment_location_based_effect_type` `spawn_particles` | `none` | `SpawnParticlesEffect.apply` | `Entity.getBbHeight`, `Entity.getBbWidth`, `Entity.getKnownMovement`, `Entity.getRandom`, `SampledFloat.sample`, `ServerLevel.sendParticles`, `SpawnParticlesEffect$PositionSource.getCoordinate`, `SpawnParticlesEffect$VelocitySource.getVelocity` | none of the write calls |

Effects left to `any`, with the write calls their classes make: `apply_exhaustion` (entity): changes a player's hunger (Bodies); `apply_impulse` (entity): moves a body (Bodies); `apply_mob_effect` (entity): changes a body (Bodies); `damage_entity` (entity): harms a body (Harm); `explode` (entity): writes blocks and harms (Space, Harm); `ignite` (entity): sets a body alight (Harm); `replace_block` (entity): writes a block (Space); `replace_disk` (entity): writes a block (Space); `set_block_properties` (entity): writes a block (Space); `summon_entity` (entity): makes a body (Bodies), puts a body on a team (the engine's); `apply_exhaustion` (location-based): changes a player's hunger (Bodies); `apply_impulse` (location-based): moves a body (Bodies); `apply_mob_effect` (location-based): changes a body (Bodies); `attribute` (location-based): changes a body's attributes (Bodies); `damage_entity` (location-based): harms a body (Harm); `explode` (location-based): writes blocks and harms (Space, Harm); `ignite` (location-based): sets a body alight (Harm); `replace_block` (location-based): writes a block (Space); `replace_disk` (location-based): writes a block (Space); `set_block_properties` (location-based): writes a block (Space); `summon_entity` (location-based): makes a body (Bodies), puts a body on a team (the engine's).

<!-- read-enchantment-effects: end -->

## Record: one conversion serves every component (U6)

The three forms a stack is written in (a command's item argument, entity NBT, a loot table's `set_components`) are written from one conversion of the JSON value (`emit::stack::snbt_of`): an integer is an int (a long past an int's range) and any other number a double, whatever numeric type the component's codec reads. That rests on the game's codecs reading a number from whichever numeric tag carries it.

**Read on the pinned server** (U6): the gallery's Gallery Blade carries `use_cooldown` `{"seconds": 2}` (an int where the codec reads a float), `weapon` `{"disable_blocking_for_seconds": 0.5, "item_damage_per_attack": 1}` (a double where it reads a float, and an int), `custom_model_data` `{"floats": [1]}` (a list of ints where it reads floats), `rarity`, `enchantment_glint_override`, `custom_data` and `!tooltip_display`. The generated class-apply PackTest of `class/wanderer` hands the kit and asserts the stack the player holds with `if items entity @s container.* <item>[<component>=<value>,…]`, an exact test of every authored component written by the same conversion, so a number the game dropped, refused or read as another value leaves no stack to count. On the gallery's PackTest ladder (the pinned 1.21.11 jar, 434 of 434 required tests passed, the load check bound to 1,958 shipped resources of 17 kinds with no refusal) the test passes: each codec read the number the conversion wrote, from the tag it was written in.

## Record: `!<id>` removes a default component

`"!<id>": {}` in a stack's `components` removes a component the item has by default, and is classed as a write of that component (spec-0144 §7). **Read site**: the pinned server jar (sha256 `f83b8e093865806f931c7e34aae41b177d4c076335263dd124c75d6d65dd1726`, its inner `server-1.21.11.jar`), named through the server mappings (sha1 `5621e9253f05fd57872bbe7f8ddf5f9a7d525955`), read with `javap -p -c`:

| Step | What the game does | Read site |
|---|---|---|
| the key | a key that starts with `!` has the `!` cut off and is read as a removal of the component the rest names; a key naming no component, or a transient one, is an error | `DataComponentPatch$PatchKey.lambda$static$2`: `String.startsWith("!")`, `String.substring(1)`, `Identifier.parse`, the `data_component_type` registry's lookup, `DataComponentType.isTransient`, `new PatchKey(type, removed)` |
| the value | a removal's value is read by `Codec.EMPTY`, so it is `{}` | `DataComponentPatch$PatchKey.valueCodec`: `removed` selects `Codec.EMPTY.codec()`, else the component's own codec |
| the patch | a removal enters the stack's patch as an empty value | `DataComponentPatch.lambda$static$0`: `Optional.empty()` for a removed key, `Optional.of(value)` otherwise |
| the stack | a component the patch holds empty is absent from the stack, whatever the item's default | `PatchedDataComponentMap.get`: the patch's `Optional` answers first (`orElse(null)`), the prototype only when the patch holds no entry |

## What the pinned server says at load

The PackTest ladder boots the pinned 1.21.11 jar (Fabric and PackTest over it) on the build's datapacks, as the game's test server (`Started game test server` in its log), and that server logs what it refused at load. It is not the dedicated server a delve ships: it reads no `server.properties` and compiles every function at `owners`, so it loads a function a delve's server drops for its level (U3 below), and the load check never sees one. `tools/lib/load-check.sh` is the one reading of those lines; `validation/packtest-run.sh` runs it over every ladder's log, and `validation/load-check-plants.sh` hands the server one broken resource of each kind to prove it.

**Read site**: a boot of the gallery build with `validation/load-check-plants/` laid into `datapack/data/dwplant/`, its log recorded under `tools/tests/fixtures/load-check/`. The lines come from the game's loaders; the jar was not decompiled, so the wording is a reading of the server's output, held by `validation/load-check-plants.sh` on the pinned image.

| Line (colour codes removed) | What it means | Plant |
|---|---|---|
| `Failed to load <what> <id> - <reason>` | the resource was dropped; `<what>` is the game's own noun: `function`, `advancement`, `predicate`, `loot table`, `tag`, `tags/function` | a function with an unknown command; a function whose component value is out of range; a function tag holding unparseable JSON; an advancement with unparseable JSON and one with an unknown trigger; a predicate with an unknown condition; a loot table whose component value is out of range; a function tag, item tag, block tag and entity-type tag naming a value that does not exist |
| `<N> resources failed to load :(` then `   - <what> <id>` per resource | PackTest's recap of the same lines, after the suite; N joins the exit code, which is why a ladder with refused resources exits with a number that is also a failed-test count | the same |
| `>> Errors in element <id>:` under `Registry loading errors:` | a registry element did not parse; the server stops, no suite runs, no count | an enchantment with no required field |
| `Unbound values in registry ...: [<ids>]` | a tag of a registry (an enchantment tag) names a value the registry lacks; the server stops | an enchantment tag naming a missing value |
| `Failed to load vanilla datapack` | the pack set did not load; follows either registry line | both |

A tag of the item, block, entity-type or function registry naming a missing value is not fatal: the tag is dropped and the line names the tag, not the missing value. A tag of the enchantment registry is fatal and the line names the missing value, not the tag.

The loader's lines name the resource by its id, and the plants are named by their plant (`dwplant:function_bad_command`), so a line names the plant that caused it.

**What the binding is.** The load check prints the number of shipped resources it enumerated from the tree by kind, over the three datapacks the ladder mounts (`datapack`, `packtest-datapack`, `creator-datapack`), the server's own `Loaded N advancements`, and the server's `Loaded N tests` beside the test files the tree holds. It is red on a tree that ships no resource, on a kind directory holding no file, on a log that never reports `Loaded N advancements` (the server did not reach the load, so an empty list says nothing), and on a count of tests loaded that differs from the files shipped. Measured on the gallery build: 1,958 resources of 17 kinds (its content's enchantment, predicate and four tag kinds among them), 433 of 433 tests, 1,669 advancements loaded; the count includes the game's own advancements, so it is stated and not compared.

## Readings owed to the load check

**U4 — the log lines a refused resource produces.** Established: the table above, by one plant per kind the spec admits (`function`, `tags/function`, `advancement`, `predicate`, `enchantment`, `tags/item`, `tags/block`, `tags/entity_type`, `tags/enchantment`) and a broken component in a command line and in a JSON resource. The plants are kept as `validation/load-check-plants/`. The baseline log of a clean boot holds other failure lines, which the rule must not read as a refusal of a resource: `Failed to load properties from file: server.properties`, `Failed to load eula.txt`, and the mannequin `Serialization errors` warning; the rule's pattern needs a `<namespace>:<path>` id followed by ` - `, and the recorded clean log is held to read as zero refusals.

**U3 — a command above the function level.** Established for the three moments, from the pinned server jar (sha256 `f83b8e093865806f931c7e34aae41b177d4c076335263dd124c75d6d65dd1726`, its bundled `brigadier-1.3.10.jar`, named through the server mappings of sha1 `5621e9253f05fd57872bbe7f8ddf5f9a7d525955`, read with `javap -c -p`), and from two boots of that jar with no mod and no network, which differ in `function-permission-level` alone.

| Moment | What the game does | Read site in the jar |
|---|---|---|
| parse | a node whose requirement the source fails is skipped, so to a source below its level the node is not in the tree: the line is `Unknown or incomplete command` at a root and `Incorrect argument for command` after `execute run` | `CommandFunction.parseCommand` calls `CommandDispatcher.parse` with the function library's compilation source and then `Commands.validateParseResults`; brigadier's `CommandDispatcher.parseNodes` continues past a child when `CommandNode.canUse` is false; `OpCommand.register` requires `Commands.hasPermission(LEVEL_ADMINS)` |
| load, a delve's server | the function is dropped whole: `Failed to load function <id>`, with the parse error and its line number | the compilation source carries the server's function level (`Commands.createCompilationContext`, handed `MinecraftServer.getFunctionCompilationPermissions`); `DedicatedServer` answers `DedicatedServerProperties.functionPermissions`, the key `function-permission-level` with the default `LevelBasedPermissionSet.GAMEMASTER`, and `server.Main` hands the same value to the first load |
| load, the game's test server | the function loads | `GameTestServer.getFunctionCompilationPermissions` returns `LevelBasedPermissionSet.OWNER`, and `GameTestServer.create` hands `OWNER` to the first load; no property is read |
| run | a plain line is parsed once, at load, into the chain the call executes. A macro line is not parsed at load: its text is kept with the compilation source and parsed at each call, so a macro line above the level loads, and a call of its function instantiates nothing: no line of that function runs, and the caller goes on | `FunctionBuilder.addMacro` builds a `MacroFunction.MacroEntry` holding the compilation source; `MacroEntry.instantiate` calls `CommandFunction.parseCommand` with it |

The two boots hold one datapack: `control` (`say`), `level2` (`gamemode adventure @a`), `op` (`say before`, `op Steve`), `stop` (`stop`), `ban` (`ban Steve`), `nested_op` (`execute run op Steve`), `macro_stop` (`say macro body before`, `$stop$(e)`, `say macro body after`) and `caller` (`say caller before`, `function dwplant:macro_stop {e:""}`, `say caller after`), with `control` and `caller` in the `load` tag.

| `function-permission-level` | Dropped at load | What the `load` tag ran |
|---|---|---|
| 2, the default | `op`, `stop`, `ban`, `nested_op` | `control`; `caller` before and after, and no line of `macro_stop`; the server keeps running |
| 4 | none | `control`; `caller` and every line of `macro_stop`; the server stops |

So spec-0144's statement holds on the server a delve ships, and does not hold on the server the ladder boots. Three things follow. The engine's static read of the tree's `permissions` is the only place a line above the level is refused before a player meets a missing function, for an emitted line as for an authored one. The load check above is silent about level by construction. A macro line above the level is never a load refusal on any server. The plants for this reading are not kept: vanilla behaviour is established once and is not a recurring check.

**U1 — the resource-location grammar.** Established from the same jar: `Identifier.validPathChar` admits `_`, `-`, `a` to `z`, `0` to `9`, `/` and `.`, and `Identifier.validNamespaceChar` the same without `/`. The path rule spec-0144 §2 states is that grammar.

## Record: `{{` and the game's grammars (U2)

A name opens at `{{` everywhere in an authored file, quoted strings included, which rests on no grammar the pinned game parses needing the two characters outside a quoted string.

**Measured**: `tests/it/command_walk.rs` (`the_gallerys_emitted_tree_holds_no_double_brace`) searches every text file of the gallery's build for `{{`: 2,091 text files at the revision that adds this record, none holding it, so no line, JSON resource or SNBT value the engine writes for the pinned game needs the two characters. The search is the gallery's whole build, the player datapack, the PackTest and creator overlays and the validation ledgers included.

**Stated, not read from the jar**: in JSON (RFC 8259 §4) `{` opens an object whose next token is a string or `}`, so `{{` stands only inside a string; SNBT writes a compound the same way, `{` followed by a key or `}`, and a list of compounds as `[{…},{…}]`. The SNBT half is the format as the game's own output writes it (every compound in the gallery's build) and was not read from the pinned jar's parser: a compound whose first key is itself a compound is not a form the engine writes, and whether the pinned parser would accept one is unread.

## Record: what each row of the command write table rests on

`crates/delvec/data/command-writes-1.21.11.tsv` (spec-0144 §5.2) classes every clause of the pinned command tree; a clause no row reaches is `any`. A clause takes the longest row that is a prefix of its path; a row ending in `$` matches only a clause that ends at the node before it. No row is more adverse than a shorter row that is its prefix: `gamerule`, `difficulty`, `random roll` and `random value` are `engine` with their queries as `$` rows of class `none`, and `return` is `call` with `return fail` and `return value` as `none`. Each row below states its class, the class that registers its root, the handler method(s) the row reaches, and the call(s) in their bytecode that make the class what it is (U5, for these rows).

<!-- read-command-writes: begin -->

Read by `tools/maintenance/read-command-writes.py` against the pinned server jar (`versions.toml [minecraft]`, sha256 `f83b8e093865806f931c7e34aae41b177d4c076335263dd124c75d6d65dd1726`, its inner `server-1.21.11.jar`), named through the server mappings piston-meta publishes for the version (sha1 `5621e9253f05fd57872bbe7f8ddf5f9a7d525955`), with `javap -p -c`. 312 of 312 row(s) read; for a `none` row, no handler named calls any of the 75 write calls the other rows cite.

| Row | Class | Registered by | Read site | Calls that make it so |
|-----|-------|---------------|-----------|-----------------------|
| `advancement grant targets everything` | `engine` | `AdvancementCommands.register` | `AdvancementCommands$Action$1` (every method) | `PlayerAdvancements.award` |
| `advancement grant targets from` | `store` | `AdvancementCommands.register` | `AdvancementCommands$Action$1` (every method) | `PlayerAdvancements.award` |
| `advancement grant targets only` | `store` | `AdvancementCommands.register` | `AdvancementCommands$Action$1` (every method) | `PlayerAdvancements.award` |
| `advancement grant targets through` | `store` | `AdvancementCommands.register` | `AdvancementCommands$Action$1` (every method) | `PlayerAdvancements.award` |
| `advancement grant targets until` | `store` | `AdvancementCommands.register` | `AdvancementCommands$Action$1` (every method) | `PlayerAdvancements.award` |
| `advancement revoke targets everything` | `engine` | `AdvancementCommands.register` | `AdvancementCommands$Action$2` (every method) | `PlayerAdvancements.revoke` |
| `advancement revoke targets from` | `store` | `AdvancementCommands.register` | `AdvancementCommands$Action$2` (every method) | `PlayerAdvancements.revoke` |
| `advancement revoke targets only` | `store` | `AdvancementCommands.register` | `AdvancementCommands$Action$2` (every method) | `PlayerAdvancements.revoke` |
| `advancement revoke targets through` | `store` | `AdvancementCommands.register` | `AdvancementCommands$Action$2` (every method) | `PlayerAdvancements.revoke` |
| `advancement revoke targets until` | `store` | `AdvancementCommands.register` | `AdvancementCommands$Action$2` (every method) | `PlayerAdvancements.revoke` |
| `attribute` | `bodies` | `AttributeCommand.register` | `AttributeCommand.setAttributeBase,addModifier,removeModifier` | `AttributeInstance.setBaseValue`, `AttributeInstance.addPermanentModifier`, `AttributeInstance.removeModifier` |
| `attribute target attribute base get` | `none` | `AttributeCommand.register` | `AttributeCommand.getAttributeBase` | `LivingEntity.getAttributeBaseValue` |
| `attribute target attribute get` | `none` | `AttributeCommand.register` | `AttributeCommand.getAttributeValue` | `LivingEntity.getAttributeValue` |
| `attribute target attribute modifier value get` | `none` | `AttributeCommand.register` | `AttributeCommand.getAttributeModifier` | `LivingEntity.getAttributes` |
| `ban` | `server` | `BanPlayerCommands.register` | `BanPlayerCommands.banPlayers` | `UserBanListEntry."<init>"` |
| `ban-ip` | `server` | `BanIpCommands.register` | `BanIpCommands.banIp` | `IpBanListEntry."<init>"` |
| `banlist` | `server` | `BanListCommands.register` | `BanListCommands` (every method) | registration only (a command above a function's level) |
| `bossbar add` | `store` | `BossBarCommands.register` | `BossBarCommands.createBar` | `CustomBossEvents.create` |
| `bossbar get` | `none` | `BossBarCommands.register` | `BossBarCommands.getValue,getMax,getVisible,getPlayers` | `CustomBossEvent.getValue` |
| `bossbar list` | `none` | `BossBarCommands.register` | `BossBarCommands.listBars` | `CustomBossEvents.getEvents` |
| `bossbar remove` | `store` | `BossBarCommands.register` | `BossBarCommands.removeBar` | `CustomBossEvents.remove` |
| `bossbar set` | `store` | `BossBarCommands.register` | `BossBarCommands.setValue,setMax,setColor,setStyle,setName,setPlayers,setVisible` | `CustomBossEvent.setValue` |
| `clear` | `holdings` | `ClearInventoryCommands.register` | `ClearInventoryCommands.clearInventory` | `Inventory.clearOrCountMatchingItems` |
| `clone` | `space` | `CloneCommands.register` | `CloneCommands.clone` | `Level.setBlock` |
| `damage` | `harm` | `DamageCommand.register` | `DamageCommand.damage` | `Entity.hurtServer` |
| `data get` | `none` | `DataCommands.register` | `DataCommands.getData` | `DataAccessor.getData` |
| `data merge block` | `space` | `DataCommands.register` | `BlockDataAccessor.setData` | `BlockEntity.loadWithComponents` |
| `data merge entity` | `bodies` | `DataCommands.register` | `EntityDataAccessor.setData` | `Entity.load` |
| `data merge storage` | `store` | `DataCommands.register` | `StorageDataAccessor.setData` | `CommandStorage.set` |
| `data modify block` | `space` | `DataCommands.register` | `BlockDataAccessor.setData` | `BlockEntity.loadWithComponents` |
| `data modify entity` | `bodies` | `DataCommands.register` | `EntityDataAccessor.setData` | `Entity.load` |
| `data modify storage` | `store` | `DataCommands.register` | `StorageDataAccessor.setData` | `CommandStorage.set` |
| `data remove block` | `space` | `DataCommands.register` | `BlockDataAccessor.setData` | `BlockEntity.loadWithComponents` |
| `data remove entity` | `bodies` | `DataCommands.register` | `EntityDataAccessor.setData` | `Entity.load` |
| `data remove storage` | `store` | `DataCommands.register` | `StorageDataAccessor.setData` | `CommandStorage.set` |
| `datapack` | `server` | `DataPackCommand.register` | `DataPackCommand.enablePack,disablePack` | `ReloadCommand.reloadPacks` |
| `datapack list` | `none` | `DataPackCommand.register` | `DataPackCommand.listEnabledPacks,listAvailablePacks` | `PackRepository.getSelectedPacks` |
| `debug` | `server` | `DebugCommand.register` | `DebugCommand.start` | `MinecraftServer.startTimeProfiler` |
| `defaultgamemode` | `engine` | `DefaultGameModeCommands.register` | `DefaultGameModeCommands.setMode` | `MinecraftServer.setDefaultGameType` |
| `deop` | `server` | `DeOpCommands.register` | `DeOpCommands.deopPlayers` | `MinecraftServer.kickUnlistedPlayers` |
| `dialog` | `engine` | `DialogCommand.register` | `DialogCommand.showDialog` | `ServerPlayer.openDialog` |
| `difficulty` | `engine` | `DifficultyCommand.register` | `DifficultyCommand.setDifficulty` | `MinecraftServer.setDifficulty` |
| `difficulty $` | `none` | `DifficultyCommand.register` | `DifficultyCommand.lambda$register$3` | `LevelAccessor.getDifficulty` |
| `effect` | `bodies` | `EffectCommands.register` | `EffectCommands.giveEffect,clearEffect,clearEffects` | `LivingEntity.addEffect`, `LivingEntity.removeEffect` |
| `enchant` | `holdings` | `EnchantCommand.register` | `EnchantCommand.enchant` | `ItemStack.enchant` |
| `execute align` | `none` | `ExecuteCommand.register` | `ExecuteCommand.lambda$register$12` | `CommandSourceStack.withPosition` |
| `execute anchored` | `none` | `ExecuteCommand.register` | `ExecuteCommand.lambda$register$13` | `CommandSourceStack.withAnchor` |
| `execute as` | `none` | `ExecuteCommand.register` | `ExecuteCommand.lambda$register$3` | `CommandSourceStack.withEntity` |
| `execute at` | `none` | `ExecuteCommand.register` | `ExecuteCommand.lambda$register$4` | `CommandSourceStack.withLevel`, `CommandSourceStack.withPosition`, `CommandSourceStack.withRotation` |
| `execute facing` | `none` | `ExecuteCommand.register` | `ExecuteCommand.lambda$register$10,lambda$register$11` | `CommandSourceStack.facing` |
| `execute if biome` | `none` | `ExecuteCommand.register` | `ExecuteCommand.lambda$addConditionals$36` | `LevelReader.getBiome` |
| `execute if block` | `none` | `ExecuteCommand.register` | `ExecuteCommand.lambda$addConditionals$35` | `BlockInWorld."<init>"` |
| `execute if blocks` | `none` | `ExecuteCommand.register` | `ExecuteCommand.checkRegions` | `BoundingBox.fromCorners` |
| `execute if data` | `none` | `ExecuteCommand.register` | `ExecuteCommand.checkMatchingData` | `NbtPathArgument$NbtPath.countMatching` |
| `execute if dimension` | `none` | `ExecuteCommand.register` | `ExecuteCommand.lambda$addConditionals$38` | `DimensionArgument.getDimension` |
| `execute if entity` | `none` | `ExecuteCommand.register` | `ExecuteCommand.lambda$addConditionals$50,lambda$addConditionals$51` | `EntityArgument.getOptionalEntities` |
| `execute if function` | `call` | `ExecuteCommand.register` | `ExecuteCommand` (every method) | `CallFunction."<init>"` |
| `execute if items` | `none` | `ExecuteCommand.register` | `ExecuteCommand.countItems` | `SlotAccess.get` |
| `execute if loaded` | `none` | `ExecuteCommand.register` | `ExecuteCommand.isChunkLoaded` | `ServerLevel.areEntitiesLoaded` |
| `execute if predicate` | `none` | `ExecuteCommand.register` | `ExecuteCommand.checkCustomPredicate` | `LootContext$Builder.create` |
| `execute if score` | `none` | `ExecuteCommand.register` | `ExecuteCommand.checkScore` | `Scoreboard.getPlayerScoreInfo` |
| `execute if stopwatch` | `none` | `ExecuteCommand.register` | `ExecuteCommand.checkStopwatch` | `Stopwatch.elapsedSeconds` |
| `execute in` | `none` | `ExecuteCommand.register` | `ExecuteCommand.lambda$register$14` | `CommandSourceStack.withLevel` |
| `execute on` | `none` | `ExecuteCommand.register` | `ExecuteCommand.createRelationOperations` | `LiteralArgumentBuilder.fork` |
| `execute positioned` | `none` | `ExecuteCommand.register` | `ExecuteCommand.lambda$register$5,lambda$register$6,lambda$register$7` | `CommandSourceStack.withPosition` |
| `execute rotated` | `none` | `ExecuteCommand.register` | `ExecuteCommand.lambda$register$8,lambda$register$9` | `CommandSourceStack.withRotation` |
| `execute run` | `call` | `ExecuteCommand.register` | `ExecuteCommand.register` | `CommandDispatcher.getRoot` |
| `execute store result block` | `space` | `ExecuteCommand.register` | `BlockDataAccessor.setData` | `BlockEntity.loadWithComponents` |
| `execute store result bossbar` | `store` | `ExecuteCommand.register` | `ExecuteCommand` (every method) | `CustomBossEvent.setValue`, `CustomBossEvent.setMax` |
| `execute store result entity` | `bodies` | `ExecuteCommand.register` | `EntityDataAccessor.setData` | `Entity.load` |
| `execute store result score` | `store` | `ExecuteCommand.register` | `ExecuteCommand` (every method) | `Scoreboard.getOrCreatePlayerScore`, `ScoreAccess.set` |
| `execute store result storage` | `store` | `ExecuteCommand.register` | `StorageDataAccessor.setData` | `CommandStorage.set` |
| `execute store success block` | `space` | `ExecuteCommand.register` | `BlockDataAccessor.setData` | `BlockEntity.loadWithComponents` |
| `execute store success bossbar` | `store` | `ExecuteCommand.register` | `ExecuteCommand` (every method) | `CustomBossEvent.setValue`, `CustomBossEvent.setMax` |
| `execute store success entity` | `bodies` | `ExecuteCommand.register` | `EntityDataAccessor.setData` | `Entity.load` |
| `execute store success score` | `store` | `ExecuteCommand.register` | `ExecuteCommand` (every method) | `Scoreboard.getOrCreatePlayerScore`, `ScoreAccess.set` |
| `execute store success storage` | `store` | `ExecuteCommand.register` | `StorageDataAccessor.setData` | `CommandStorage.set` |
| `execute summon` | `bodies` | `ExecuteCommand.register` | `ExecuteCommand.spawnEntityAndRedirect` | `SummonCommand.createEntity` |
| `execute unless biome` | `none` | `ExecuteCommand.register` | `ExecuteCommand.lambda$addConditionals$36` | `LevelReader.getBiome` |
| `execute unless block` | `none` | `ExecuteCommand.register` | `ExecuteCommand.lambda$addConditionals$35` | `BlockInWorld."<init>"` |
| `execute unless blocks` | `none` | `ExecuteCommand.register` | `ExecuteCommand.checkRegions` | `BoundingBox.fromCorners` |
| `execute unless data` | `none` | `ExecuteCommand.register` | `ExecuteCommand.checkMatchingData` | `NbtPathArgument$NbtPath.countMatching` |
| `execute unless dimension` | `none` | `ExecuteCommand.register` | `ExecuteCommand.lambda$addConditionals$38` | `DimensionArgument.getDimension` |
| `execute unless entity` | `none` | `ExecuteCommand.register` | `ExecuteCommand.lambda$addConditionals$50,lambda$addConditionals$51` | `EntityArgument.getOptionalEntities` |
| `execute unless function` | `call` | `ExecuteCommand.register` | `ExecuteCommand` (every method) | `CallFunction."<init>"` |
| `execute unless items` | `none` | `ExecuteCommand.register` | `ExecuteCommand.countItems` | `SlotAccess.get` |
| `execute unless loaded` | `none` | `ExecuteCommand.register` | `ExecuteCommand.isChunkLoaded` | `ServerLevel.areEntitiesLoaded` |
| `execute unless predicate` | `none` | `ExecuteCommand.register` | `ExecuteCommand.checkCustomPredicate` | `LootContext$Builder.create` |
| `execute unless score` | `none` | `ExecuteCommand.register` | `ExecuteCommand.checkScore` | `Scoreboard.getPlayerScoreInfo` |
| `execute unless stopwatch` | `none` | `ExecuteCommand.register` | `ExecuteCommand.checkStopwatch` | `Stopwatch.elapsedSeconds` |
| `experience` | `holdings` | `ExperienceCommand.register` | `ExperienceCommand$Type` (every method) | `ServerPlayer.setExperiencePoints`, `ServerPlayer.setExperienceLevels` |
| `experience query` | `none` | `ExperienceCommand.register` | `ExperienceCommand.queryExperience` | registration only (a command above a function's level) |
| `fetchprofile` | `server` | `FetchProfileCommand.register` | `FetchProfileCommand.resolveName,resolveId` | `Services.profileResolver` |
| `fill` | `space` | `FillCommand.register` | `FillCommand.fillBlocks` | `BlockInput.place` |
| `fillbiome` | `space` | `FillBiomeCommand.register` | `FillBiomeCommand` (every method) | `ChunkAccess.fillBiomesFromNoise` |
| `forceload` | `engine` | `ForceLoadCommand.register` | `ForceLoadCommand.changeForceLoad` | `ServerLevel.setChunkForced` |
| `forceload query` | `none` | `ForceLoadCommand.register` | `ForceLoadCommand.queryForceLoad,listForceLoad` | `ServerLevel.getForceLoadedChunks` |
| `function` | `call` | `FunctionCommand.register` | `FunctionCommand` (every method) | `CallFunction."<init>"` |
| `gamemode` | `engine` | `GameModeCommand.register` | `GameModeCommand.setGameMode` | `ServerPlayer.setGameMode` |
| `gamerule` | `engine` | `GameRuleCommand.register` | `GameRuleCommand.setRule` | `GameRules.set` |
| `gamerule advance_time $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule advance_weather $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule allow_entering_nether_using_portals $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule block_drops $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule block_explosion_drop_decay $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule command_block_output $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule command_blocks_work $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule drowning_damage $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule elytra_movement_check $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule ender_pearls_vanish_on_death $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule entity_drops $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule fall_damage $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule fire_damage $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule fire_spread_radius_around_player $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule forgive_dead_players $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule freeze_damage $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule global_sound_events $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule immediate_respawn $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule keep_inventory $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule lava_source_conversion $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule limited_crafting $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule locator_bar $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule log_admin_commands $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule max_block_modifications $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule max_command_forks $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule max_command_sequence_length $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule max_entity_cramming $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule max_minecart_speed $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule max_snow_accumulation_height $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:advance_time $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:advance_weather $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:allow_entering_nether_using_portals $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:block_drops $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:block_explosion_drop_decay $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:command_block_output $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:command_blocks_work $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:drowning_damage $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:elytra_movement_check $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:ender_pearls_vanish_on_death $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:entity_drops $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:fall_damage $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:fire_damage $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:fire_spread_radius_around_player $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:forgive_dead_players $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:freeze_damage $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:global_sound_events $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:immediate_respawn $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:keep_inventory $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:lava_source_conversion $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:limited_crafting $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:locator_bar $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:log_admin_commands $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:max_block_modifications $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:max_command_forks $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:max_command_sequence_length $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:max_entity_cramming $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:max_minecart_speed $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:max_snow_accumulation_height $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:mob_drops $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:mob_explosion_drop_decay $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:mob_griefing $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:natural_health_regeneration $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:player_movement_check $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:players_nether_portal_creative_delay $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:players_nether_portal_default_delay $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:players_sleeping_percentage $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:projectiles_can_break_blocks $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:pvp $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:raids $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:random_tick_speed $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:reduced_debug_info $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:respawn_radius $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:send_command_feedback $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:show_advancement_messages $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:show_death_messages $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:spawn_mobs $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:spawn_monsters $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:spawn_patrols $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:spawn_phantoms $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:spawn_wandering_traders $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:spawn_wardens $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:spawner_blocks_work $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:spectators_generate_chunks $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:spread_vines $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:tnt_explodes $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:tnt_explosion_drop_decay $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:universal_anger $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule minecraft:water_source_conversion $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule mob_drops $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule mob_explosion_drop_decay $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule mob_griefing $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule natural_health_regeneration $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule player_movement_check $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule players_nether_portal_creative_delay $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule players_nether_portal_default_delay $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule players_sleeping_percentage $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule projectiles_can_break_blocks $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule pvp $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule raids $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule random_tick_speed $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule reduced_debug_info $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule respawn_radius $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule send_command_feedback $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule show_advancement_messages $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule show_death_messages $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule spawn_mobs $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule spawn_monsters $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule spawn_patrols $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule spawn_phantoms $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule spawn_wandering_traders $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule spawn_wardens $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule spawner_blocks_work $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule spectators_generate_chunks $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule spread_vines $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule tnt_explodes $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule tnt_explosion_drop_decay $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule universal_anger $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `gamerule water_source_conversion $` | `none` | `GameRuleCommand.register` | `GameRuleCommand.queryRule` | `GameRules.get` |
| `give` | `holdings` | `GiveCommand.register` | `GiveCommand.giveItem` | `Inventory.add` |
| `help` | `none` | `HelpCommand.register` | `HelpCommand` (every method) | `CommandSourceStack.sendSuccess` |
| `item` | `holdings` | `ItemCommands.register` | `ItemCommands.setEntityItem,setBlockItem` | `SlotAccess.set`, `Container.setItem` |
| `jfr` | `server` | `JfrCommand.register` | `JfrCommand.startJfr` | `JvmProfiler.start` |
| `kick` | `server` | `KickCommand.register` | `KickCommand.kickPlayers` | `ServerCommonPacketListenerImpl.disconnect` |
| `kill` | `harm` | `KillCommand.register` | `KillCommand.kill` | `Entity.kill` |
| `list` | `none` | `ListPlayersCommand.register` | `ListPlayersCommand` (every method) | `CommandSourceStack.sendSuccess` |
| `locate` | `none` | `LocateCommand.register` | `LocateCommand` (every method) | `CommandSourceStack.sendSuccess` |
| `loot` | `holdings` | `LootCommand.register` | `LootCommand.playerGive,setSlots,blockReplace` | `Inventory.add`, `SlotAccess.set`, `Container.setItem` |
| `me` | `none` | `EmoteCommands.register` | `EmoteCommands` (every method) | `ChatType.bind` |
| `msg` | `none` | `MsgCommand.register` | `MsgCommand.sendMessage` | `ServerPlayer.sendChatMessage` |
| `op` | `server` | `OpCommand.register` | `OpCommand.opPlayers` | `MinecraftServer.getPlayerList` |
| `pardon` | `server` | `PardonCommand.register` | `PardonCommand.pardonPlayers` | `MinecraftServer.getPlayerList` |
| `pardon-ip` | `server` | `PardonIpCommand.register` | `PardonIpCommand.unban` | `MinecraftServer.getPlayerList` |
| `particle` | `none` | `ParticleCommand.register` | `ParticleCommand.sendParticles` | `ServerLevel.sendParticles` |
| `perf` | `server` | `PerfCommand.register` | `PerfCommand.startProfilingDedicatedServer` | `MinecraftServer.startRecordingMetrics` |
| `place` | `space` | `PlaceCommand.register` | `PlaceCommand.placeTemplate,placeFeature,placeJigsaw,placeStructure` | `StructureTemplate.placeInWorld`, `ConfiguredFeature.place`, `JigsawPlacement.generateJigsaw` |
| `playsound` | `none` | `PlaySoundCommand.register` | `PlaySoundCommand.playSound` | `ClientboundSoundPacket."<init>"` |
| `publish` | `server` | `PublishCommand.register` | `PublishCommand.publish` | `MinecraftServer.publishServer` |
| `random reset` | `engine` | `RandomCommand.register` | `RandomCommand.resetSequence,resetAllSequences` | `RandomSequences.reset`, `RandomSequences.clear` |
| `random roll` | `engine` | `RandomCommand.register` | `RandomCommand.randomSample` | `ServerLevel.getRandomSequence` |
| `random roll range $` | `none` | `RandomCommand.register` | `RandomCommand.randomSample` | `Level.getRandom`; `ServerLevel.getRandomSequence` only on the branch another row classes (read by hand) |
| `random value` | `engine` | `RandomCommand.register` | `RandomCommand.randomSample` | `ServerLevel.getRandomSequence` |
| `random value range $` | `none` | `RandomCommand.register` | `RandomCommand.randomSample` | `Level.getRandom`; `ServerLevel.getRandomSequence` only on the branch another row classes (read by hand) |
| `recipe` | `holdings` | `RecipeCommand.register` | `RecipeCommand.giveRecipes,takeRecipes` | `ServerPlayer.awardRecipes`, `ServerPlayer.resetRecipes` |
| `reload` | `server` | `ReloadCommand.register` | `ReloadCommand.reloadPacks` | `MinecraftServer.reloadResources` |
| `return` | `call` | `ReturnCommand.register` | `ReturnCommand` (every method) | `ReturnCommand$ReturnFromCommandCustomModifier."<init>"` |
| `return fail` | `none` | `ReturnCommand.register` | `ReturnCommand` (every method) | `ReturnCommand$ReturnValueCustomExecutor."<init>"` |
| `return value` | `none` | `ReturnCommand.register` | `ReturnCommand` (every method) | `ReturnCommand$ReturnValueCustomExecutor."<init>"` |
| `ride` | `bodies` | `RideCommand.register` | `RideCommand.mount,dismount` | `Entity.startRiding`, `Entity.stopRiding` |
| `rotate` | `bodies` | `RotateCommand.register` | `RotateCommand.rotate` | `Entity.forceSetRotation` |
| `save-all` | `server` | `SaveAllCommand.register` | `SaveAllCommand.saveAll` | `MinecraftServer.saveEverything` |
| `save-off` | `server` | `SaveOffCommand.register` | `SaveOffCommand` (every method) | registration only (a command above a function's level) |
| `save-on` | `server` | `SaveOnCommand.register` | `SaveOnCommand` (every method) | registration only (a command above a function's level) |
| `say` | `none` | `SayCommand.register` | `SayCommand` (every method) | `ChatType.bind` |
| `schedule clear` | `call` | `ScheduleCommand.register` | `ScheduleCommand.remove` | `TimerQueue.remove` |
| `schedule function` | `call` | `ScheduleCommand.register` | `ScheduleCommand` (every method) | `TimerQueue.schedule` |
| `scoreboard objectives add` | `store` | `ScoreboardCommand.register` | `ScoreboardCommand.addObjective` | `Scoreboard.addObjective` |
| `scoreboard objectives list` | `none` | `ScoreboardCommand.register` | `ScoreboardCommand.listObjectives` | `Scoreboard.getObjectives` |
| `scoreboard objectives modify` | `store` | `ScoreboardCommand.register` | `ScoreboardCommand.setDisplayName,setRenderType,setDisplayAutoUpdate,setObjectiveFormat` | `Objective.setDisplayName`, `Objective.setRenderType` |
| `scoreboard objectives remove` | `store` | `ScoreboardCommand.register` | `ScoreboardCommand.removeObjective` | `Scoreboard.removeObjective` |
| `scoreboard objectives setdisplay` | `engine` | `ScoreboardCommand.register` | `ScoreboardCommand.setDisplaySlot,clearDisplaySlot` | `Scoreboard.setDisplayObjective` |
| `scoreboard players add` | `store` | `ScoreboardCommand.register` | `ScoreboardCommand.addScore` | `ScoreAccess.set` |
| `scoreboard players display` | `store` | `ScoreboardCommand.register` | `ScoreboardCommand.setScoreDisplay,setScoreNumberFormat` | `ScoreAccess.display`, `ScoreAccess.numberFormatOverride` |
| `scoreboard players enable` | `store` | `ScoreboardCommand.register` | `ScoreboardCommand.enableTrigger` | `ScoreAccess.unlock` |
| `scoreboard players get` | `none` | `ScoreboardCommand.register` | `ScoreboardCommand.getScore` | `Scoreboard.getPlayerScoreInfo` |
| `scoreboard players list` | `none` | `ScoreboardCommand.register` | `ScoreboardCommand.listTrackedPlayers,listTrackedPlayerScores` | `Scoreboard.getTrackedPlayers` |
| `scoreboard players operation` | `store` | `ScoreboardCommand.register` | `ScoreboardCommand.performOperation` | `Scoreboard.getOrCreatePlayerScore`, `OperationArgument$Operation.apply` |
| `scoreboard players remove` | `store` | `ScoreboardCommand.register` | `ScoreboardCommand.removeScore` | `ScoreAccess.set` |
| `scoreboard players reset` | `engine` | `ScoreboardCommand.register` | `ScoreboardCommand.resetScores` | `Scoreboard.resetAllPlayerScores` |
| `scoreboard players reset targets objective` | `store` | `ScoreboardCommand.register` | `ScoreboardCommand.resetScore` | `Scoreboard.resetSinglePlayerScore` |
| `scoreboard players set` | `store` | `ScoreboardCommand.register` | `ScoreboardCommand.setScore` | `Scoreboard.getOrCreatePlayerScore`, `ScoreAccess.set` |
| `seed` | `none` | `SeedCommand.register` | `SeedCommand` (every method) | `ServerLevel.getSeed` |
| `setblock` | `space` | `SetBlockCommand.register` | `SetBlockCommand.setBlock` | `BlockInput.place` |
| `setidletimeout` | `server` | `SetPlayerIdleTimeoutCommand.register` | `SetPlayerIdleTimeoutCommand.setIdleTimeout` | `MinecraftServer.setPlayerIdleTimeout` |
| `setworldspawn` | `engine` | `SetWorldSpawnCommand.register` | `SetWorldSpawnCommand.setSpawn` | `ServerLevel.setRespawnData` |
| `spawnpoint` | `engine` | `SetSpawnCommand.register` | `SetSpawnCommand.setSpawn` | `ServerPlayer.setRespawnPosition` |
| `spectate` | `bodies` | `SpectateCommand.register` | `SpectateCommand.spectate` | `ServerPlayer.setCamera` |
| `spreadplayers` | `bodies` | `SpreadPlayersCommand.register` | `SpreadPlayersCommand.setPlayerPositions` | `Entity.teleportTo` |
| `stop` | `server` | `StopCommand.register` | `StopCommand` (every method) | `MinecraftServer.halt` |
| `stopsound` | `none` | `StopSoundCommand.register` | `StopSoundCommand.stopSound` | `ServerCommonPacketListenerImpl.send` |
| `stopwatch create` | `store` | `StopwatchCommand.register` | `StopwatchCommand.createStopwatch` | `Stopwatches.add` |
| `stopwatch query` | `none` | `StopwatchCommand.register` | `StopwatchCommand.queryStopwatch` | `Stopwatch.elapsedSeconds` |
| `stopwatch remove` | `store` | `StopwatchCommand.register` | `StopwatchCommand.removeStopwatch` | `Stopwatches.remove` |
| `stopwatch restart` | `store` | `StopwatchCommand.register` | `StopwatchCommand.restartStopwatch` | `Stopwatches.update` |
| `summon` | `bodies` | `SummonCommand.register` | `SummonCommand.createEntity` | `EntityType.loadEntityRecursive` |
| `tag targets add` | `store` | `TagCommand.register` | `TagCommand.addTag` | `Entity.addTag` |
| `tag targets list` | `none` | `TagCommand.register` | `TagCommand.listTags` | `Entity.getTags` |
| `tag targets remove` | `store` | `TagCommand.register` | `TagCommand.removeTag` | `Entity.removeTag` |
| `team` | `engine` | `TeamCommand.register` | `TeamCommand.createTeam,joinTeam` | `Scoreboard.addPlayerTeam`, `Scoreboard.addPlayerToTeam` |
| `team list` | `none` | `TeamCommand.register` | `TeamCommand.listTeams,listMembers` | `Scoreboard.getPlayerTeams` |
| `teammsg` | `none` | `TeamMsgCommand.register` | `TeamMsgCommand.sendMessage` | `ServerPlayer.sendChatMessage` |
| `teleport` | `bodies` | `TeleportCommand.register` | `TeleportCommand.performTeleport` | `Entity.teleportTo` |
| `tell` | `none` | `MsgCommand.register` | `MsgCommand` (every method) | `LiteralArgumentBuilder.redirect` |
| `tellraw` | `none` | `TellRawCommand.register` | `TellRawCommand` (every method) | `ServerPlayer.sendSystemMessage` |
| `test` | `server` | `TestCommand.register` | `TestCommand` (every method) | registration only (a command above a function's level) |
| `tick` | `server` | `TickCommand.register` | `TickCommand.setTickingRate,setFreeze` | `ServerTickRateManager.setTickRate` |
| `time add` | `engine` | `TimeCommand.register` | `TimeCommand.addTime` | `ServerLevel.setDayTime` |
| `time query` | `none` | `TimeCommand.register` | `TimeCommand.getDayTime` | `Level.getDayTime` |
| `time set` | `engine` | `TimeCommand.register` | `TimeCommand.setTime` | `ServerLevel.setDayTime` |
| `title` | `none` | `TitleCommand.register` | `TitleCommand` (every method) | `ServerCommonPacketListenerImpl.send` |
| `tm` | `none` | `TeamMsgCommand.register` | `TeamMsgCommand` (every method) | `LiteralArgumentBuilder.redirect` |
| `tp` | `bodies` | `TeleportCommand.register` | `TeleportCommand.performTeleport` | `Entity.teleportTo` |
| `transfer` | `server` | `TransferCommand.register` | `TransferCommand.transfer` | `ClientboundTransferPacket."<init>"` |
| `trigger` | `store` | `TriggerCommand.register` | `TriggerCommand.addValue,setValue,simpleTrigger` | `ScoreAccess.add`, `ScoreAccess.set` |
| `version` | `none` | `VersionCommand.register` | `VersionCommand` (every method) | `WorldVersion.id` |
| `w` | `none` | `MsgCommand.register` | `MsgCommand` (every method) | `LiteralArgumentBuilder.redirect` |
| `waypoint` | `engine` | `WaypointCommand.register` | `WaypointCommand.mutateIcon` | `ServerWaypointManager.trackWaypoint` |
| `waypoint list` | `none` | `WaypointCommand.register` | `WaypointCommand.listWaypoints` | `ServerWaypointManager.transmitters` |
| `weather` | `engine` | `WeatherCommand.register` | `WeatherCommand.setClear,setRain,setThunder` | `ServerLevel.setWeatherParameters` |
| `whitelist` | `server` | `WhitelistCommand.register` | `WhitelistCommand.addPlayers,enableWhitelist` | `UserWhiteListEntry."<init>"`, `MinecraftServer.setUsingWhitelist` |
| `worldborder` | `engine` | `WorldBorderCommand.register` | `WorldBorderCommand.setSize,setCenter` | `WorldBorder.setSize`, `WorldBorder.setCenter` |
| `worldborder get` | `none` | `WorldBorderCommand.register` | `WorldBorderCommand.getSize` | `WorldBorder.getSize` |
| `xp` | `none` | `ExperienceCommand.register` | `ExperienceCommand.register` | `LiteralArgumentBuilder.redirect` |

<!-- read-command-writes: end -->

## Record: what each row of the condition atom table rests on (spec-0145 U1, U2, U4)

`crates/delvec/data/condition-atoms-1.21.11.tsv` (spec-0145 §4.1) gives a reading to clause ends under `execute if` of the pinned tree, and `compiler::condition` reads the form a clause is written in. `execute unless` holds the clause ends `execute if` holds; each row reads one of them, and every other is opaque. `compiler::condition`'s test `the_atom_table_is_held_to_the_pinned_tree` prints them, and `the_clause_ends_under_execute_if_are_the_trees` counts them a second way, off the raw vendored JSON.

**Read site** (spec-0145 U1, U2, U4): the pinned server jar (sha256 `f83b8e093865806f931c7e34aae41b177d4c076335263dd124c75d6d65dd1726`, its inner `server-1.21.11.jar`), named through the pinned server mappings (sha1 `5621e9253f05fd57872bbe7f8ddf5f9a7d525955`), read with `javap -p -c`.

**Polarity, for every row** (spec-0145 U1). `unless` is the exact negation of `if` at each clause end a row reads.

| What the game does | Read site |
|---|---|
| `if` and `unless` are one tree each, built by one method whose boolean is the polarity | `ExecuteCommand.register` calls `ExecuteCommand.addConditionals` under the literal `if` with `true` and under `unless` with `false` |
| a clause that ends the line passes when its test equals the polarity, and otherwise fails the command | `ExecuteCommand.lambda$addConditional$67`: `CommandPredicate.test` compared with the boolean, else `SimpleCommandExceptionType.create` thrown |
| a clause the chain goes on from passes the source on exactly when its test equals the polarity | `ExecuteCommand.lambda$addConditional$65` → `ExecuteCommand.expect`: `Collections.singleton(source)` when the two are equal, `Collections.emptyList()` otherwise |
| `entity` and `items` count: `if` passes on a count above 0, `unless` on 0 | `ExecuteCommand.createNumericConditionalHandler`: `lambda$createNumericConditionalHandler$62` (above 0) for `if`, `$64` (0) for `unless`; the forks `lambda$addConditionals$50` (`Collection.isEmpty`) and `$53` (count above 0) through `ExecuteCommand.expect` |

**`story`** — `score target targetObjective matches range`, the holder and objective a `{{score:flag/…}}` or `{{score:state/…}}` name, either polarity; an `unless` of a two-sided range is opaque.

| What the game does | Read site |
|---|---|
| the holder's score on the objective is looked up by name; a holder with none is false to `if`, so true to `unless` | `ExecuteCommand.lambda$addConditionals$49` → `ExecuteCommand.checkScore(CommandContext, MinMaxBounds$Ints)`: `ScoreHolderArgument.getName`, `ObjectiveArgument.getObjective`, `Scoreboard.getPlayerScoreInfo`, `false` on `null` |
| otherwise the range is matched, both bounds inclusive, either absent | `MinMaxBounds$Ints.matches(int)`: false when the low bound is present and above the value; true when the high bound is absent or not below it |

That a score nothing has written reads false to `if` is also measured on the pinned server (`docs/reference/delvec/compiler/seeding.md`).

**`place`** — `if entity @a[{{within:<place>}}]`, or `@s[…]` in a `player` condition, with no other argument; `unless` is opaque.

| What the game does | Read site |
|---|---|
| `if entity` passes when the selector finds at least one entity; finding none is no error | `ExecuteCommand.lambda$addConditionals$50` and `$51` read `EntityArgument.getOptionalEntities` |
| `@a` is every player, alive or not, in any game mode | `EntitySelectorParser.parseSelector`: `@a` takes no result limit, `ORDER_ARBITRARY`, players only, and no `isAlive` predicate (`@e` and `@n` add one) |
| the six arguments make a box at their own corner, and a body is in it when its bounding box meets the box | `EntitySelectorParser.getSelector`: `createAabb` over `dx`, `dy`, `dz`, from `min(0, d)` to `max(0, d) + 1` on each axis; `EntitySelectorParser.lambda$getSelector$9` takes each of `x`, `y`, `z` given in place of the source position's; `EntitySelector.getAbsoluteAabb` (`AABB.move`); `EntitySelector.lambda$getPredicate$2`: `Entity.getBoundingBox`, `AABB.intersects` |
| a selector with any of the six, or `distance`, reads only the dimension the clause runs in | `EntitySelectorOptions` handlers of `x`, `y`, `z`, `dx`, `dy`, `dz` and `distance` call `EntitySelectorParser.setWorldLimited`; `EntitySelector.findPlayers` reads `ServerLevel.getPlayers` of `CommandSourceStack.getLevel` when the selector is world-limited, `PlayerList.getPlayers` otherwise |
| `@s[…]` is the executor, when the box admits it | `EntitySelector.findPlayers`: the current entity, `CommandSourceStack.getEntity`, tested by the same predicate |

That the box admits a body whose hitbox meets it is also what the census of riders rests on (the `state[].counts` record of `docs/reference/compiler.md`, `emit::coords::box_selector_args`).

**`holding`** — `if items entity @a <slots> <item>`, or `@s` in a `player` condition, with no argument; the slots `weapon.mainhand` or `container.*`; the item predicate one bare item id; `unless` is opaque.

| What the game does | Read site |
|---|---|
| the count is summed over every entity the selector finds, every slot of the range and every stack the predicate accepts, and `if` passes on a sum above 0 | `ExecuteCommand.lambda$addConditionals$53` and `$54` → `ExecuteCommand.countItems(Iterable, SlotRange, Predicate)`: per `SlotProvider`, per slot of `SlotRange.slots`, `SlotProvider.getSlot`, `SlotAccess.get`, `Predicate.test`, `ItemStack.getCount` added |
| a selector that finds nothing fails the clause under either polarity, and is no count of 0 | `EntityArgument.getEntities`: an empty `Collection` throws `EntityArgument.NO_ENTITIES_FOUND` |

**spec-0145 U4, what `if items entity` answers over several entities**: true when any one of them holds, in one of the named slots, a stack the predicate accepts. So `if items entity @a …` is "a member holds it", what the `holding` row lowers to, and the row reads `@a` beside `@s`. With no player online the clause fails; the condition tick's line then sets nothing, and the score stays 0. That `weapon.mainhand` is the held stack is the `interact` objective's `requires_item` test; that `container.*` reaches every inventory slot is the class-apply test of spec-0144's U6 above.

**spec-0145 U2, the forms whose answer depends on the executor or the position.** A selector's origin is the source's position with each of `x=`, `y=`, `z=` given put in place of its component, so a selector that states all three has an origin of its own.

| Form | What it reads | Read site |
|---|---|---|
| `@s` | the executor | `EntitySelector.findEntities` and `findPlayers`: the current entity is `CommandSourceStack.getEntity` |
| a selector's origin | the position, where any of `x=`, `y=`, `z=` is absent | both call the selector's position function on `CommandSourceStack.getPosition`; `EntitySelectorParser.lambda$getSelector$9` replaces each component given, `$8` is the identity when none is |
| `distance=` | a distance from the origin | `EntitySelector.lambda$getPredicate$3`: `Entity.distanceToSqr` of the origin, `MinMaxBounds$Doubles.matchesSqr` |
| `dx=`, `dy=`, `dz=` | a box at the origin | `EntitySelector.getAbsoluteAabb`: `AABB.move` to the origin |
| `@p`, `@n`, `sort=nearest`, `sort=furthest` with `limit=` | the bodies nearest or furthest from the origin, cut to the limit | `EntitySelectorParser.parseSelector`: `@p` and `@n` take `ORDER_NEAREST` and a limit of 1; `EntitySelector.sortAndLimit`: the order over `Entity.distanceToSqr` of the origin (`EntitySelectorParser.lambda$static$3`, `$5`), then `List.subList` to the limit; with no limit the order changes no set |
| a coordinate with `~` | the position | `WorldCoordinates.getPosition`: `CommandSourceStack.getPosition`, added by `WorldCoordinate.get` to a relative coordinate |
| a coordinate with `^` | the position, rotation and anchor | `LocalCoordinates.getPosition`: `CommandSourceStack.getAnchor`, `getRotation`, `Vec3.applyLocalCoordinatesToRotation` |

So `compiler::condition::party_reads` names `@s` always, and `@p`, `@n`, a sorted limit, `distance=` and any of `dx=`, `dy=`, `dz=` in a selector that does not carry all of `x=`, `y=` and `z=`, and a `~` or `^` coordinate. A `{{within:…}}` name expands to all six arguments and reads neither. `@r` and `sort=random` read neither (`EntitySelectorParser.lambda$static$6`, `Collections.shuffle`).

Two more things the source carries are read by a clause and are not among those forms. **The dimension**: a block position is read in `CommandSourceStack.getLevel` (`if block`, `if biome` and `if loaded` in `ExecuteCommand.lambda$addConditionals$35` to `$37`, `if items block` in `$56`), `if dimension` compares it (`$38`), and a world-limited selector reads its players; a delve plays in one dimension, and `if dimension` is opaque. **A predicate's context**: `if predicate` tests the file with the loot origin at the position and `this` the executor (`ExecuteCommand.checkCustomPredicate`: `LootParams$Builder.withParameter` of `LootContextParams.ORIGIN`, `withOptionalParameter` of `LootContextParams.THIS_ENTITY`), so a predicate whose conditions read `this` or the origin reads where and as whom the clause runs. The clause end is opaque whole and the file is not opened, so `party_reads` does not refuse it.

## Record: what each read row of the behaviour and body tables rests on (spec-0148 U1, U2)

`crates/dsl/data/block-behaviour-1.21.11.tsv` (spec-0148 §6.1) and `crates/delvec/data/body-classes-1.21.11.tsv` (§8.1) each pair a mechanical measure per column with a declared reading list in their dumper (`tools/maintenance/dump-block-behaviour.py`, `tools/maintenance/dump-body-classes.py`). Every entry of a list carries its read site in the dumper; this record states the measures' game names as the jar holds them and every row entered as read. A row no entry reads stands at its column's most adverse value and is never a reason to refuse a block or a body.

**Read site** (U1, U2): the pinned server jar (sha256 `f83b8e093865806f931c7e34aae41b177d4c076335263dd124c75d6d65dd1726`, its inner `server-1.21.11.jar`), named through the pinned server mappings (sha1 `5621e9253f05fd57872bbe7f8ddf5f9a7d525955`), read with `javap -p -c` from a JDK 21; per-block and per-type values asked of the booted registries by `tools/maintenance/behaviour/BehaviourDump.java` and `tools/maintenance/bodyclasses/BodyClassDump.java`.

### The names the measures start from

| spec-0148 recalled | The jar holds | Where the measure reads it |
|---|---|---|
| `Fallable` | `net.minecraft.world.level.block.Fallable`, an interface | the block class assignable to it, asked of the JVM |
| `BlockBehaviour.isRandomlyTicking` | `BlockBehaviour.isRandomlyTicking(BlockState)`, reached per state through `BlockBehaviour$BlockStateBase.isRandomlyTicking()` | the state's answer, every state of the registry |
| a state that carries a fluid | `BlockBehaviour$BlockStateBase.getFluidState()`, `FluidState.isEmpty()` | every state |
| a class that schedules its own tick when placed | `BlockBehaviour.onPlace` reaching `ScheduledTickAccess.scheduleTick` (its four overloads, block and fluid) through the block's own classes | the walk `set_by` makes |
| the `neighborChanged` of each reader | `BlockBehaviour.neighborChanged`, the method `dump-redstone.py`'s `READINGS` cites for the doors, trapdoors and gates | read per class |
| `Entity.canBeCollidedWith` | `Entity.canBeCollidedWith(Entity)` | a class of the type below `Entity` declaring it |
| `Mob`, `Projectile`, `Enemy` | `net.minecraft.world.entity.Mob`; `net.minecraft.world.entity.projectile.Projectile`; `net.minecraft.world.entity.monster.Enemy`, an interface | the type's class assignable to each, asked of the JVM |
| the default attribute suppliers | `DefaultAttributes.hasSupplier` / `getSupplier`, `AttributeSupplier.hasAttribute(Attributes.ATTACK_DAMAGE)` | every registered type, at run time |
| `MinecartCommandBlock`, `MinecartSpawner` | `net.minecraft.world.entity.vehicle.minecart.MinecartCommandBlock` and `MinecartSpawner`; the measure is a call of `BaseCommandBlock` or `BaseSpawner` from the type's own classes | the type's own classes |
| a type's class | the factory each registration in `EntityType.<clinit>` binds, by `invokedynamic`; `ServerPlayer` for `minecraft:player`, registered with no factory | `javap -c -p -v`, the bootstrap method handles followed |

157 entity types, the count `entity-bodies-1.21.11.json` holds, are both the types `EntityType.<clinit>` registers and the running registry's.

### `sets`: the rows entered as read

| Blocks | What each input sets | Read site |
|---|---|---|
| `lever` | `use` and `burst`: `powered` to `true` or `false`, stays | `LeverBlock.useWithoutItem` calls `pull`, which cycles `POWERED` and calls `Level.setBlock(pos, state, 3)`; nothing schedules it back. `LeverBlock.onExplosionHit` calls `pull` when `Explosion.canTriggerBlocks()` |
| the 12 wooden buttons | `use` and `burst`: `powered` to `true`, lapses after 30 ticks; `touch`: `powered` to `true` while an arrow lies in it | `ButtonBlock.useWithoutItem` returns `CONSUME` when `POWERED`, else `press`: `POWERED` true, `Level.setBlock`, `scheduleTick(ticksToStayPressed)`; `tick` calls `checkPressed`, which sets `POWERED` to whether an `AbstractArrow` lies in the shape when `type.canButtonBeActivatedByArrows()`, else false; `entityInside` returns unless that holds and the button is unpowered; `onExplosionHit` calls `press` when `Explosion.canTriggerBlocks()` and the button is unpowered. `ticksToStayPressed` 30 and `canButtonBeActivatedByArrows` true asked of each block |
| `stone_button`, `polished_blackstone_button` | `use` and `burst`: `powered` to `true`, lapses after 20 ticks; `touch`: nothing | as above, with `ticksToStayPressed` 20 and `canButtonBeActivatedByArrows` false |
| the 12 wooden pressure plates | `touch`: `powered` to `true` while any entity is on it | `BasePressurePlateBlock.entityInside` calls `checkPressed` when its signal is 0; `PressurePlateBlock.getSignalStrength` counts `Entity` for `PressurePlateSensitivity.EVERYTHING`; while on, `scheduleTick(getPressedTime())`, 20, checks again |
| `stone_pressure_plate`, `polished_blackstone_pressure_plate` | `touch`: `powered` to `true` while a living entity is on it | as above, counting `LivingEntity` for `MOBS` |
| `light_weighted_pressure_plate`, `heavy_weighted_pressure_plate` | `touch`: `power` to 1–15 while entities are on it | `WeightedPressurePlateBlock.getSignalStrength` is `ceil(min(count, maxWeight) / maxWeight × 15)` over `Entity`; `setSignalForState` sets `POWER`; `getPressedTime` 10 |
| the 20 doors and 20 trapdoors a hand opens | `use` and `burst`: `open` to `true` or `false`, stays | `DoorBlock.useWithoutItem` and `TrapDoorBlock.useWithoutItem` return `PASS` unless `type.canOpenByHand()`, else cycle `OPEN` and call `Level.setBlock`; the copper ones' classes (`WeatheringCopperDoorBlock`, `WeatheringCopperTrapDoorBlock`) declare no use or explosion hook (`docs/reference/doors-by-hand.md`). `DoorBlock.onExplosionHit` calls `setOpen(!OPEN)` when `Explosion.canTriggerBlocks()`, `HALF` is `LOWER`, `type.canOpenByHand()` and the door is unpowered; `TrapDoorBlock.onExplosionHit` calls `toggle` on the same tests, `HALF` aside |
| `iron_door`, `iron_trapdoor` | `use` and `burst`: nothing | the same hooks return `PASS`, and `onExplosionHit` sets nothing: `canOpenByHand` is false for the iron set type |
| the 12 fence gates | `use`: `open` to `true` or `false`, and `facing` to the player's facing when it opens, stays; `burst`: `open` to `true` or `false`, stays | `FenceGateBlock.useWithoutItem` consults no set type: open, it sets `OPEN` false; shut, it sets `OPEN` true and, when the player faces opposite the gate's `FACING`, `FACING` to the player's; then `Level.setBlock(pos, state, 10)`. `FenceGateBlock.onExplosionHit`, when `Explosion.canTriggerBlocks()` and the gate is unpowered, sets `OPEN` to its negation and calls `Level.setBlockAndUpdate`; `FACING` is untouched |
| `target` | `shot`: `power` to 1–15, lapses after 8 ticks | `TargetBlock.onProjectileHit` calls `updateRedstoneOutput`: `getRedstoneStrength` is `max(1, ceil(15 × clamp((0.5 − the hit's greatest axis distance from the face centre) / 0.5, 0, 1)))`; unless a tick is already scheduled, `setOutputPower` sets `OUTPUT_POWER` and `scheduleTick` 20 ticks for an `AbstractArrow`, 8 for any other projectile; `tick` sets `OUTPUT_POWER` to 0. The hold entered is the shorter |

The hold of each `lapses` value (U1): 30 ticks for a wooden button, 20 for a stone and a polished blackstone one, 8 for a target. Every other block `set_by` finds (139 rows over 45 classes) is entered `unread`.

### `kept`: the rows entered as read

| Blocks | Reading | Read site |
|---|---|---|
| every door, trapdoor and fence gate (54) | `keeps[powered=false]`: a state whose `powered` is false is kept with no signal; one whose `powered` is true closes at its next neighbour update | `DoorBlock.neighborChanged`: signal = `hasNeighborSignal` of its cell or its other half; when the neighbour is no door and the signal differs from `POWERED`, `setBlock` with `POWERED` and `OPEN` set to the signal; otherwise nothing. `TrapDoorBlock.neighborChanged` and `FenceGateBlock.neighborChanged`: the same comparison of `hasNeighborSignal(pos)` with `POWERED`. `OPEN` is compared with nothing |
| `redstone_wire` | `reverts[power=0]`: with no signal it returns to `power=0`; laid at rest it is kept | `RedStoneWireBlock.neighborChanged` calls `updatePowerStrength`, which sets `POWER` to the strength its neighbours give whenever the two differ |
| `repeater` | `reverts[powered=false]` | `DiodeBlock.neighborChanged` calls `checkTickOnNeighbor`, which schedules a tick when `shouldTurnOn` differs from `POWERED`; `DiodeBlock.tick` sets `POWERED` to `shouldTurnOn` |
| `comparator` | `reverts[powered=false]` | `ComparatorBlock.checkTickOnNeighbor` schedules a tick when its output or `shouldTurnOn` differs from what it holds; its `tick` calls `refreshOutputState`, which sets `POWERED` to `shouldTurnOn` |

Every other reader (57 rows over 29 classes) is entered `unread`.

### `self`: the rows entered as read

`flows`, `falls` and `breaks` are the measures' own answers. Exactly seven ids carry a fluid in every state — `water`, `lava`, `bubble_column`, `kelp`, `kelp_plant`, `seagrass`, `tall_seagrass` — and every other id that carries one does so in its `waterlogged=true` states alone (410 ids). The one tick read: `FallingBlock.tick`, `falls` (`onPlace` calls `Level.scheduleTick(pos, this, getDelayAfterPlace())`; `tick` returns unless `FallingBlock.isFree` of the state below and the cell is above the level's floor, then `FallingBlockEntity.fall`). `water` and `lava` schedule their fluid's tick on placing (`LiquidBlock.onPlace`), which no block tick runs: their `flows`. Every other tick (60 methods) is entered `unread`.

### The body table: the rows entered as read

| Types | Column | Reading | Read site |
|---|---|---|---|
| the 20 boats and rafts | `solid` | `yes` | `AbstractBoat.canBeCollidedWith` returns true |
| `shulker` | `solid` | `yes` | `Shulker.canBeCollidedWith` returns `isAlive()` |
| `happy_ghast` | `solid` | `yes` | `HappyGhast.canBeCollidedWith` returns false for a baby or an unharnessed ghast and true for a harnessed one standing still or carrying a player above it: read at its most solid |
| `block_display`, `item_display`, `text_display`, `marker`, `interaction` | `moves`, `harms` | `still`, `no` | no method of the class chain below `Entity` calls `Entity.move`, `applyGravity`, `hurtServer`, `hurtOrSimulate`, `addEffect` or `explode` (`Marker.tick` is a bare `return`) |
| `item_frame`, `glow_item_frame` | `moves`, `harms` | `still`, `no` | `BlockAttachedEntity.tick` only checks `survives()` and drops the frame; `ItemFrame.move`, called from outside, drops it; `ItemFrame.hurtServer` is its own being hit |
| `armor_stand`, `mannequin` | `moves`, `harms` | `falls`, `no` | no `Mob`: no goal or brain moves or attacks; `LivingEntity.travel` moves it by gravity and pushes; `LivingEntity`'s `hurtServer` calls are on itself (cramming, suffocation, `kill`) |
| `item` | `moves`, `harms` | `falls`, `no` | `ItemEntity.tick` calls `applyGravity` then `Entity.move`, and hurts nothing |
| `falling_block` | `moves`, `harms`, `changes_blocks` | `falls`, `strikes`, `yes:carried:column` | `FallingBlockEntity.tick` applies gravity and moves; `causeFallDamage` hurts every living body in its box; `tick` lays the block it carries where it lands and `fall` clears the cell it leaves |
| `player` | `moves` | `self` | a member steers it |
| the 20 boats and rafts, `minecart` | `moves`, `harms` | `self`, `no` | `AbstractBoat.tick` calls `controlBoat`, which a passenger steers; `AbstractMinecart.move` follows a rail, which a powered rail drives; both push another body (`Entity.push`) and hurt none |
| `pig`, `villager`, `zombie_horse`, `bat`, `chicken`, `cod`, `salmon`, `donkey`, `horse` | `harms` | `no` | no `Enemy`, no `attack_damage` in the default supplier (which `Mob.doHurtTarget` reads), and no projectile or explosion in its goals or brain; `ZombieHorse.addBehaviourGoals` adds `FloatGoal` and `TemptGoal` alone |
| the 65 living types whose only block writes are `LivingEntity`'s | `changes_blocks` | `ruled` | `LivingEntity.createWitherRose` reads `GameRules.MOB_GRIEFING` and writes nothing when it is false; `startSleeping` and the `stopSleeping` lambda set a bed's `OCCUPIED`, and a sleep is started only by `Player.startSleepInBed` and the villager brain's `SleepInBed` |
| `zombie`, `husk`, `drowned`, `zombie_villager`, `zombified_piglin` | `changes_blocks` | `ruled` | `LivingEntity`'s writes as above; `BreakDoorGoal.canUse` and `RemoveBlockGoal.canUse` return false unless `GameRules.MOB_GRIEFING`; `DoorInteractGoal.setOpen`, `BreakDoorGoal`'s superclass's, is called by `OpenDoorGoal` alone, which their goals do not construct |
| `vindicator` | `changes_blocks` | `yes:doors_by_hand:frame+1` | `Vindicator.registerGoals` constructs `VindicatorBreakDoorGoal` (a `BreakDoorGoal`, held off by `MOB_GRIEFING`) and `AbstractIllager$RaiderOpenDoorGoal`, an `OpenDoorGoal` that opens and closes by `DoorInteractGoal.setOpen` a door on its path that `DoorBlock.isWoodenDoor` admits (a `DoorBlock` whose set type `canOpenByHand`) |
| `villager` | `changes_blocks` | `yes:doors_by_hand\|beds:frame+48` | its brain's `InteractWithDoor` opens and closes such a door on its path by `DoorBlock.setOpen`; `SleepInBed` sleeps in the bed its `HOME` memory names, which `AcquirePoi` finds within 48 cells, and `startSleeping` sets its `OCCUPIED`; `HarvestFarmland.checkExtraStartConditions` returns false unless `MOB_GRIEFING` |
| `lightning_bolt` | `moves`, `harms`, `changes_blocks` | `still`, `strikes`, `yes:lightning_rod\|weathering_copper:frame+9` | `LightningBolt.tick` calls no `Entity.move` and no gravity, and calls `Entity.thunderHit` on every body in its box (three cells out, three below, nine above), which hurts it and sets it alight; `powerLightningRod` calls `LightningRodBlock.onLightningStrike` on a rod at its strike position (`getStrikePosition`, the cell beneath it); `clearCopperOnLightningStrike` sets a `WeatheringCopper` block there to its first state and walks three to five times, one to eight steps each, through `BlockPos.randomInCube(random, 10, pos, 1)`, setting each `WeatheringCopper` block it steps on to its previous state — every cell within eight of the strike position; `spawnFire` writes nothing unless `ServerLevel.canSpreadFireAround`, which `fire_spread_radius_around_player` 0 answers false |
| `frog` | `changes_blocks` | `yes:frogspawn:frame+1` | `LivingEntity`'s writes as above, and its brain's: `FrogAi` constructs `TryLaySpawnOnWaterNearLand` with `Blocks.FROGSPAWN`, whose behaviour runs only while the `IS_PREGNANT` memory is present (set by breeding) and the frog is on the ground and out of water; for each horizontal side of the cell beneath it whose collision shape has an empty top face and whose fluid is water, it sets the cell above — the frog's own height, one cell to the side — to frogspawn when that cell is air |
| `command_block_minecart`, `spawner_minecart` | `runs_commands` | `yes` | `MinecartCommandBlock` holds a `BaseCommandBlock`; `MinecartSpawner` a `BaseSpawner` |

A read `changes_blocks` entry names in the dumper every block-write site of the type's own classes it accounts for; a pin that adds one refuses the entry. Every other flagged column of every other type is entered `unread`; the table's header prints the counts.

## Record: the form of a write clause (spec-0148 §2.1)

`crates/delvec/data/write-forms-1.21.11.tsv` names, for a clause end of the four facts (`space`, `bodies`, `holdings`, `harm` in the command write table), the forms a clause ending there may take and the arguments that decide its target; every other argument the clause passes is its value. Its rows are paths of the vendored tree (`commands-1.21.11.json`), read structurally: what each form writes in the game is owed by the round that enters it (spec-0148 U3, U7). `compiler::authored::forms`' test `the_form_table_is_held_to_the_pinned_tree` prints the clause ends of the four facts, the number a row reads by fact, and the number left unread, and `the_clause_ends_of_the_facts_are_the_trees` counts the first a second way, off the raw tree and the write table's text. A row names more than one form where the target decides among them (a `teleport` of one engine body by its name, of the party, or of the content's own bodies); `tp` is a `redirect`, which writes nothing itself while the `teleport` clause it redirects to is read in its place. A position the clause does not name is the source's (`~`), and a body it does not name is the executor (`@s`).

## Record: what `setblock`, `fill` and `clone` write (spec-0148 U3)

`compiler::authored::space` reads each form of §4.1 as the cells it writes and the block it lays there. Each statement it rests on, as the pinned game holds it.

**Read site** (U3): the pinned server jar (sha256 `f83b8e093865806f931c7e34aae41b177d4c076335263dd124c75d6d65dd1726`, its inner `server-1.21.11.jar`), named through the pinned server mappings (sha1 `5621e9253f05fd57872bbe7f8ddf5f9a7d525955`), read with `javap -p -c -constants`.

| What the game does | Read site |
|---|---|
| every position argument of the three commands is read as loaded: a corner, a source or a destination in a chunk that is not loaded refuses the whole command, before any write | `SetBlockCommand` and `FillCommand` take each position through `BlockPosArgument.getLoadedBlockPos`, which throws `ERROR_NOT_LOADED` unless `ServerLevel.hasChunkAt` and `ERROR_OUT_OF_WORLD` unless `isInWorldBounds`; `CloneCommands.clone` asks `hasChunksAt` of the source box and the destination box and throws `BlockPosArgument.ERROR_NOT_LOADED` |
| `setblock` with `replace`, bare or `strict`, places the block; `strict` places it with no neighbour update | `SetBlockCommand.setBlock`: `BlockInput.place(level, pos, 2 | (strict ? 816 : 256))`, then `updateNeighboursOnBlockSet` unless strict |
| `setblock … keep` places only where the cell is empty, and otherwise fails, leaving the cell | the `keep` node's predicate is `LevelReader.isEmptyBlock` of the `BlockInWorld`; `setBlock` throws `ERROR_FAILED` when the predicate does not hold |
| `setblock … destroy` destroys the cell's block with its drops first | `SetBlockCommand.setBlock` for `Mode.DESTROY`: `ServerLevel.destroyBlock(pos, true)` |
| a `fill` or a `clone` whose box holds more cells than `max_block_modifications` is refused whole, before any write | `FillCommand.fillBlocks` and `CloneCommands.clone` compare the box's spans' product with `GameRules.MAX_BLOCK_MODIFICATIONS` and throw `ERROR_AREA_TOO_LARGE` |
| `fill` bare, `replace` or `strict` writes every cell of the box; `keep` and `replace <filter>` write only the cells the predicate admits | `FillCommand.fillBlocks` iterates `BlockPos.betweenClosed` of the box and skips a cell the predicate (`isEmptyBlock` for `keep`, the `block_predicate` for a filter) does not admit |
| `fill … outline` writes the cells on the box's faces and leaves the inside; `hollow` writes the faces and the inside as `HOLLOW_CORE`, air | `FillCommand$Mode`: `OUTLINE`'s filter returns the block on a face cell and `null` (untouched) inside; `HOLLOW`'s returns the block on a face and `FillCommand.HOLLOW_CORE`, a `BlockInput` of `Blocks.AIR`, inside |
| `fill … destroy` destroys each cell's block with its drops first | `FillCommand$Mode.DESTROY`'s affector is `ServerLevel.destroyBlock(pos, true)` |
| `clone` copies each source cell's block, and its block entity's data with its components | `CloneCommands.clone` reads `getBlockEntity`, saves it with `BlockEntity.saveCustomOnly` and its `components()` into `CloneBlockEntityInfo`, and loads both at the destination |
| `clone … move` clears the source | `CloneCommands.clone` for `Mode.MOVE` writes `Blocks.BARRIER` then `Blocks.AIR` over each source cell |

So `destroy` is a write of Holdings whose stacks are the game's own loot, and a clone of a block entity carries data the engine does not read; both stay refused. A box past `max_block_modifications`, which a delve leaves at its default of 32,768, writes nothing (`DW1176`), and a write into a chunk nothing loads writes nothing (the build holds every written column loaded).

## Record: what a block does by itself (spec-0148 U4)

What the closure of what a cell may hold (`compiler::mayhold::close`, `docs/reference/compiler.md`, *What a block does by itself*) rests on.

**Read site** (U4): the pinned server jar (sha256 `f83b8e093865806f931c7e34aae41b177d4c076335263dd124c75d6d65dd1726`, its inner `server-1.21.11.jar`), named through the pinned server mappings (sha1 `5621e9253f05fd57872bbe7f8ddf5f9a7d525955`), read with `javap -p -c` (JDK 21).

- **A fluid spreads only down and to the four sides.** `FlowingFluid.spread` asks the cell `BlockPos.below()` and spreads there with `Direction.DOWN` (`spreadTo`); otherwise it calls `spreadToSides`, whose targets `getSpread` takes from `Direction.Plane.HORIZONTAL` alone. No path writes the fluid upward. The closure's reach is the assembled world's flow model (`assembled::flood`), which spreads every horizontal way to the decay range and down without limit, so it says no less than these two moves give.
- **A fluid also replaces a block it flows into.** A cell `assembled::flood_role` reads as not damming (air, a thin block, a vine) is entered, and the closure lays the fluid there: a torch the water reaches is, in the account, a cell that may hold water.
- **A falling block falls only straight down.** `FallingBlockEntity.tick` discards an air block, then `applyGravity`, `move(MoverType.SELF, deltaMovement)`, `applyEffectsFromBlocks` and `handlePortal`; it calls neither `Entity.baseTick` nor `updateInWaterStateAndDoFluidPushing`, so no fluid pushes it, and `FallingBlock.tick` starts it from rest (`FallingBlockEntity.fall`). It enters a cell `FallingBlock.isFree` admits (`support-bases-1.21.11.tsv`, flag `f`). A piston or an explosion could move it sideways; neither is a write a delve admits (`DW1047`, `tnt_explodes false`).
- **A supported block goes on the loss of its supports.** The support table is the game's own `canSurvive` per state (`support-1.21.11.tsv`); a block whose rule fails is replaced at its next shape update. The other way a block of this class goes is the flow above, which the closure lays as the fluid.
- **The cells a `PlaceOnWaterBlockItem` places into.** `PlaceOnWaterBlockItem.useOn` returns `InteractionResult.PASS`: a use on a block places nothing. `use` clips the player's look with `ClipContext.Fluid.SOURCE_ONLY`, takes the hit with its position moved to `BlockPos.above()`, and hands it to `BlockItem.useOn`: the block goes in the cell above the fluid source looked at. `WaterlilyBlock.mayPlaceOn` keeps a lily pad where the cell below holds `Fluids.WATER` (a water source, a waterlogged block included) or an `IceBlock`, and the cell above that holds no fluid; `FrogspawnBlock`'s own test asks the same water source below and no fluid above. A lava source is clipped and refused by both. The closure lays the block over every cell that may hold water, flowing water included, which says more than the game does.

## Record: what a cell holds after its water is cleared

What `nav::world::water` rests on: the flow model asked of the cells a clear reaches.

**Measured** on the pinned server jar (sha256 `f83b8e093865806f931c7e34aae41b177d4c076335263dd124c75d6d65dd1726`) by `tools/maintenance/probe-drained-water.py`: each case is a trench one cell wide between stone sides, left to settle, cleared, and read cell by cell 15 seconds later. 10 cases, every one as the model answers it.

| Cleared | What stands after |
|---|---|
| a pool of nine sources, whole, by one `fill … air`, by one `setblock … air` a cell, or by `fill … air replace water` | every cell is air |
| the same with the source at its mouth left | the source, then flowing water at levels 1 to 7, then air |
| one cell between two sources | a source again |
| the cells beside a `waterlogged=true` slab | flowing water at levels 1 to 7, then air |
| the cells beside the same slab with `waterlogged=false` | every cell is air |
| the one source of a flow | every cell is air: the flow drains |
| `fill … air strict`, the source at the mouth left | every cleared cell is air and stays so: no neighbour was updated |
| `fill … air strict` on the one source of a flow | the source's cell is air and the flow stands on |

## Record: when an authored line runs, and as whom (spec-0148 U5, U6)

`compiler::authored::certainty` reads a line as certain when its parse is the write alone or the write after `execute positioned {{pos:…}}`, no earlier line of its function is a `return` in any form, and it is no macro line; and a function's executor as the join over the ways it is entered. Each statement it rests on, as the pinned game holds it.

**Read site** (U5, U6): the pinned server jar (sha256 `f83b8e093865806f931c7e34aae41b177d4c076335263dd124c75d6d65dd1726`, its inner `server-1.21.11.jar`), named through the pinned server mappings (sha1 `5621e9253f05fd57872bbe7f8ddf5f9a7d525955`), and the brigadier library it ships (`com/mojang/brigadier/1.3.10`, sha256 `c8ee4136e474ac7723ca2b432ec8d1a2bc88ef7d1ec57c314ba9e33cdc83dd75`), read with `javap -p -c`.

**U5, that `execute positioned <pos>` passes the chain on unchanged.**

| What the game does | Read site |
|---|---|
| `positioned <pos>` is a single redirect back to `execute` | `ExecuteCommand.register`: the `pos` argument (`Vec3Argument.vec3`) is built with `RequiredArgumentBuilder.redirect(CommandNode, SingleRedirectModifier)` |
| a single redirect hands on exactly one source for the one it is given | brigadier `ArgumentBuilder.redirect(CommandNode, SingleRedirectModifier)` forwards with `lambda$redirect$1`: `Collections.singleton` of the modifier's answer |
| the source handed on is the same source moved: the executor and everything else kept, the position the argument's, the anchor the feet | `ExecuteCommand.lambda$register$5`: `CommandSourceStack.withPosition(Vec3Argument.getVec3(ctx, "pos"))`, then `withAnchor(EntityAnchorArgument$Anchor.FEET)` |

**U5, that a `return` ends its function.**

| What the game does | Read site |
|---|---|
| `return <value>` and `return fail` end the function's frame | `ReturnCommand$ReturnValueCustomExecutor.run` and `ReturnCommand$ReturnFailCustomExecutor.run`: `Frame.returnSuccess` or `Frame.returnFailure`, then `Frame.discard` on `ExecutionControl.currentFrame` |
| ending a frame drops every queued entry at its depth or deeper: the function's lines not yet run | `Frame.discard` calls `Frame$FrameControl.discard`, which `ExecutionContext.frameControlForDepth` binds to `ExecutionContext.discardAtDepthOrHigher` |
| `return run <command>` ends the frame when its chain reaches the command, and goes on to the next line when no source is left | `ReturnCommand$ReturnFromCommandCustomModifier.apply`: an empty source list queues `FallthroughTask.instance` (when the chain is a return); otherwise `Frame.discard`, then the next stage |

So a `return` in any form, a conditional one (`execute if … run return …`) included, may end its function, and every line after it is uncertain.

**U5, that a failed command does not end its function.**

| What the game does | Read site |
|---|---|
| a function's lines are queued in order as separate entries of one frame | `CallFunction.execute`: `ContinuationTask.schedule` over `InstantiatedFunction.entries` |
| a command that fails is reported and returns; nothing discards the frame | `tasks.ExecuteCommand.execute` catches `CommandSyntaxException` and calls `ExecutionCommandSource.handleError`; `BuildContexts.execute` catches it around `ContextChain.runModifier` the same way |

The queue as a whole stops past the command limit (`ExecutionContext.runCommandQueue`: "Command execution stopped due to limit"), which `compiler::chain` keeps every chain of a delve within.

**U6, who a function runs as from each way it is entered.**

| Way in | Executor | Read site |
|---|---|---|
| `schedule function` (and a scheduled tag) | nobody: the server's source | `FunctionCallback.handle` and `FunctionTagCallback.handle` call `ServerFunctionManager.execute` with `ServerFunctionManager.getGameLoopSender`, which is `MinecraftServer.createCommandSourceStack` (a `CommandSourceStack` built with a null entity, at the world's spawn) with its permission and output set |
| a plain `function` call, and a function tag it names | the caller's own source at that clause | `FunctionCommand.queueFunctionsNoReturn` and `queueFunctionsAsReturn` queue `CallFunction`, bound to the clause's source (`FunctionCommand.instantiateAndQueueFunctions`) |
| an advancement's reward | the member it is granted to | `AdvancementRewards.grant(ServerPlayer)`: `ServerFunctionManager.execute` with `ServerPlayer.createCommandSourceStack`, its output suppressed and its permission set |
| an enchantment's `run_function` | the affected entity, of any type | `RunFunction.apply`: `MinecraftServer.createCommandSourceStack`, then `withEntity` of the entity the effect is applied to, `withLevel`, `withPosition`, `withRotation` |
| a `run` with no `audience` and no `in` | the bundle's own source: a member for a party's or one player's bundle, the server's for a scheduled one | the engine's own emission: `emit::effect`, `Verb::Run` writes `function <ns>:<path>` in the bundle, and `emit::effect::Audience` states each bundle's source |
| a `run` addressed to players or bodies | each one addressed, at its place | `emit::effect::run_as`: `execute as <who> at @s run function <ns>:<path>` |

So `@s` is read where the join is one of nobody, a member, a named body or the selector of the line's own `execute as`; the bundle's own source, an enchantment's entity, `execute on` and `execute summon` are not read.

## Record: whom a volume the content deals catches, and what an untyped `damage` deals (spec-0148 U8)

A lethal volume the content deals (`dealt_by: content`) keeps the tag `dw_caught_<id>` on each member it catches, by the selector the engine's own kill re-binds a member by (`emit::caught_members`: `@a[<box>,tag=!dw_cutscene]`), and the content harms those members with `damage`. Two statements about the pinned game that rests on.

**Read site**: the pinned server jar and mappings named in the record above, read with `javap -p -c -constants`; the jar's own `data/minecraft/tags/damage_type/bypasses_invulnerability.json`; and the engine's emitters, read at the revision of this record.

| Statement | Read at |
|---|---|
| `damage <target> <amount>` with no type deals `minecraft:generic` | `DamageCommand.lambda$register$0` (the `amount` node's executor) passes `CommandSourceStack.getLevel().damageSources().generic()` to `DamageCommand.damage` |
| `damage`'s `target` takes one entity, so a selector that may stand for several members does not parse there | `commands-1.21.11.json`: the `damage target` node declares `amount: single`; `commands::single_entity_violation`. The content's shape is the engine's own: `execute as {{caught:<id>}} run damage @s …` |
| a member in spectator is never caught: every `gamemode spectator` the engine emits is paired with `tag … add dw_cutscene` in the same function (a cutscene's start, a respawn wait's start and tick), and the tag leaves with `gamemode adventure` in the same function (a cutscene's end, a respawn wait's release); the selector carries `tag=!dw_cutscene` | `emit::cutscene` (`start`, `cs_end_<id>`, `cs_repair`), `emit::respawn` (`rw_start`, `rw_tick`, `rw_release`); `@a` itself admits a spectator (the record of what a condition's clause reads, above) |
| and were one caught, no damage type the content may write harms it: a spectator's abilities are invulnerable, and `Player.hurtServer` returns before any damage unless the type is in `#bypasses_invulnerability` | `GameType.updatePlayerAbilities` sets `Abilities.invulnerable` for `SPECTATOR`; `Player.hurtServer` returns `false` when `Abilities.invulnerable` and the source is not `#bypasses_invulnerability`; the tag holds `minecraft:out_of_world` and `minecraft:generic_kill`, neither of which `DamageKind` offers |

The spec stated the second half as "never caught by the selector"; the reading is narrower and stronger: the selector catches no member the engine puts in spectator, and a spectator the selector did catch would take no harm a content line may deal.

## Record: what a `summon`'s data does, and what three authored lines are read as (spec-0148 U7, §11)

A `make` (`summon <type> <pos> [<data>]`) is read for five top-level keys of its data, and three authored forms are read as the story's own verbs (`hand` as `give-item`, `affect-party` as `give-effect`, `strike-here` as `lightning`). The statements about the pinned game those readings rest on.

**Read site**: the pinned server jar (sha256 `f83b8e093865806f931c7e34aae41b177d4c076335263dd124c75d6d65dd1726`, its inner `server-1.21.11.jar`), named through the pinned server mappings (sha1 `5621e9253f05fd57872bbe7f8ddf5f9a7d525955`), read with `javap -p -c -constants` from a JDK 21.

| Statement | Read at |
|---|---|
| `Tags` gives the body its tags | `Entity.load(ValueInput)` reads `Tags` with a string-set codec into `Entity.tags` |
| `NoGravity` turns gravity off | `Entity.load(ValueInput)` reads the boolean `NoGravity` (default `false`) into `Entity.setNoGravity` |
| `NoAI` turns a mob's mind off | `Mob.readAdditionalSaveData(ValueInput)` reads the boolean `NoAI` into `Mob.setNoAi`; the engine reads a mob so made as `falls` (the column beneath the place), which holds every place a body with no mind can come to |
| each of `Passengers` is made at the same place, riding the body | `EntityType.loadEntityRecursive` reads the list `Passengers`, loads each entry by the same method and calls `Entity.startRiding(vehicle, true, false)` on it |
| a falling block's `BlockState` is the block it lays, and `TileEntityData` the block entity's data it carries | `FallingBlockEntity.readAdditionalSaveData(ValueInput)` reads `BlockState` into its block state and `TileEntityData` into its block-entity compound |
| a `summon` makes the body from its data with the `id` set to the type | `SummonCommand.createEntity` copies the data, puts the type's id under `id`, and calls `EntityType.loadEntityRecursive` |
| an integer position a name writes into `summon` or `execute positioned` is the cell's centre on X and Z, its floor on Y | both arguments are `Vec3Argument.vec3()` (`centerCorrect` true); `WorldCoordinates.parseDouble` passes `centerCorrect` for X and Z and `false` for Y; `WorldCoordinate.parseDouble` adds `0.5` to an absolute coordinate written with no `.` when asked. So `summon minecraft:lightning_bolt {{pos:a}}` lands where the `lightning` effect's `summon` (`emit::lightning`, at `nav::cell_center`) does |
| `effect give <targets> <effect> <seconds>` gives amplifier 0 and shows particles; `… <amplifier>` shows particles; `… <hideParticles>` hides them when `true` | the executors of `EffectCommands.register` call `giveEffect(…, seconds, 0, true)`, `(…, seconds, amplifier, true)` and `(…, seconds, amplifier, !hideParticles)`: the `give-effect` effect's own defaults (amplifier absent = 0, `hide_particles` absent = `false`) |

**The verb and the line, compared** (spec-0148 §11). A form is entered only where the story's verb emits no line the authored clause lacks that a proof rests on:

| Form | The verb's lines | The authored line | Entered |
|---|---|---|---|
| `hand` | `give-item` to the party: `function <ns>:grant_<i>` — the `give` and a count that makes an absent member owed their stack on return (`emit::grant`); otherwise `give @a <stack> <count>` | `give @a <stack> [<count>]` | yes: no proof reads the grant's count (`emit::grant` alone writes and reads it); a story item's stack is read bare, a component on it is `DW1149` |
| `affect-party` | `effect give <who> <effect> <seconds> <amplifier> <hide>` (`emit::effect::effect_give_command`) | `effect give @a <effect> <seconds> [<amplifier>] [<hideParticles>]` | yes: the same command, the defaults read above |
| `strike-here` | `summon minecraft:lightning_bolt <x+0.5> <y> <z+0.5>` (`emit::lightning`) | `summon minecraft:lightning_bolt {{pos:…}}`, or offset under `execute positioned` | yes: the same cell, read above |
| `put-party` | a call of the party carry: each member seated on a cell of their own, a member watching a cutscene kept under the camera with the destination as their seat (`emit::teleport`) | `teleport @a {{pos:…}}` | no: the reach and cutscene proofs rest on the seating and the keep, and the line has neither; `DW1149` |

## Record: what the values of `block_dig`'s `status` and `use_entity`'s `mouse` mean (spec-0147 U1)

The pinned protocol table (`minecraft-data` 3.112.0, `pc/1.21.11/protocol.json`) names the fields and types the values and not what they mean: `block_dig.status` is a `varint`, `use_entity.mouse` a `varint` whose value `2` selects the three position floats and `0` or `2` the `hand`. The values are the ordinals of two enums the server reads with `FriendlyByteBuf.readEnum` and a client writes with `writeEnum`, which is a varint of `Enum.ordinal`.

**Read site**: the pinned server jar (sha256 `f83b8e093865806f931c7e34aae41b177d4c076335263dd124c75d6d65dd1726`, its inner `server-1.21.11.jar`), named through the pinned server mappings (sha1 `5621e9253f05fd57872bbe7f8ddf5f9a7d525955`), read with `javap -p -c -constants` from a JDK 21: the static initialisers of `ServerboundPlayerActionPacket$Action` and `ServerboundInteractPacket$ActionType`, the constructors and `write` of both packets, `FriendlyByteBuf.readEnum` and `writeEnum`, and `ServerGamePacketListenerImpl.handlePlayerAction` with its `$SwitchMap` class.

| Packet field | Value | Constant | What the handler does |
|---|---|---|---|
| `block_dig.status` | 0 | `START_DESTROY_BLOCK` | the start of a strike on a block: in no step (an adventure-mode player's strike reaches nothing, *Record: a blow on a block*) |
| | 1 | `ABORT_DESTROY_BLOCK` | the end of a strike with no break |
| | 2 | `STOP_DESTROY_BLOCK` | the end of a strike that breaks |
| | 3 | `DROP_ALL_ITEMS` | `ServerPlayer.drop(true)`, unless a spectator: the whole stack leaves the hand (`drop` with `all`) |
| | 4 | `DROP_ITEM` | `ServerPlayer.drop(false)`, unless a spectator: one of the stack leaves the hand (`drop`) |
| | 5 | `RELEASE_USE_ITEM` | `ServerPlayer.releaseUsingItem`: the release of a held use (`use-item` with `for`) |
| | 6 | `SWAP_ITEM_WITH_OFFHAND` | the off hand: in no step |
| | 7 | `STAB` | the spear's thrust: in no step |
| `use_entity.mouse` | 0 | `INTERACT` | the body's own interaction, with a `hand` (`use-body`, `mount`) |
| | 1 | `ATTACK` | the player's attack on the body (`strike-body`) |
| | 2 | `INTERACT_AT` | an interaction at a point of the body, with the point and a `hand`: in no step |

The ordinals agree with the `mouse` switch of the protocol table (`2` selects the point, `0` and `2` the hand), which is the second reading the table gives of the same enum. The five constants a step uses are the ones above; the others are named and used by no step. The harness executes none of them before the bot performs plays.

## Record: the inputs of the pinned game, each packet classed (spec-0147 §2.2)

**Read site**: `minecraft-data` 3.112.0 as `harness/package-lock.json` pins it, `pc/1.21.11/protocol.json`, `play.toServer`: the packets a 1.21.11 client sends in the play state. `crates/dsl/data/serverbound-play-packets-1.21.11.json` is that list, written by `tools/maintenance/extract-serverbound-play-packets.py` (two methods: the varint id mapper and the codec's params switch, which must name the same packets), and `crates/dsl/tests/it/play_inputs.rs` holds it to the table below in both directions. The test prints the packets classed of the packets enumerated.

A step of a play is one input a player's client sends (`dsl::play::STEP_KINDS`). Every packet is classed once:

| Class | What its packets are | In the alphabet as |
|---|---|---|
| `moving` | where the body is and which way it looks | `go`, `look`, `sneak`, `jump`, `dismount`; sprinting is how fast a `go` is made and is no step |
| `acting` | what the player does to the world with a hand | `use-item`, `use-block`, `use-body`, `strike-body`, `mount`, `hold`, `drop` |
| `screen` | a click, a choice or a typed value in a container, trade, crafting, enchanting, beacon, book, sign or recipe screen | nothing: a screen is a second alphabet whose answer is Holdings |
| `words` | a typed line, a command, a dialog's button, a click on a line of the chat | the answer to a question an act asks first; nothing else: talk is the engine's own surface |
| `tool` | picking a block, and the tools of creative mode, an operator and a spectator | nothing: a delve's player is none of them |
| `session` | the connection's own traffic: acknowledgements, keep-alives, settings, resource packs | nothing: no content reads them |

The third column of a row names the kinds of the alphabet the packet carries, or says nothing and why. `wait` is the one kind with no packet: the game runs. A `use-item` held for ticks releases the use with `block_dig`; `drop` is 3 or 4, the release is 5 (the record on the values above); `block_dig` 0, a strike on a block, is in no step. A `jump` on foot is no packet of its own: the client's physics makes it and the movement packets report the body rising, and the server reads the `jump` flag of `player_input` only in an advancement's input predicate (`InputPredicate`, the one reader of `Input.jump` in the pinned server jar). A mount's jump is `entity_action` with START_RIDING_JUMP, which calls the vehicle's `PlayerRideableJumping.handleStartJump` (`ServerGamePacketListenerImpl.handlePlayerCommand`).

| Packet | Class | In the alphabet as |
|---|---|---|
| `abilities` | moving | nothing: a delve's player has no flight to toggle |
| `entity_action` | moving | `jump` made mounted (START_RIDING_JUMP); sprinting is how fast a go is made |
| `flying` | moving | `go` |
| `look` | moving | `look` |
| `player_input` | moving | `go`, `sneak`, `dismount`; the `jump` flag is sent and no step's answer reads it |
| `position_look` | moving | `go`, `jump` on foot |
| `position` | moving | `go`, `jump` on foot |
| `steer_boat` | moving | `go` |
| `teleport_confirm` | moving | nothing: the answer to a teleport the server sent |
| `vehicle_move` | moving | `go` |
| `arm_animation` | acting | `strike-body` |
| `block_dig` | acting | `drop`, `use-item` |
| `block_place` | acting | `use-block` |
| `held_item_slot` | acting | `hold` |
| `use_entity` | acting | `use-body`, `strike-body`, `mount` |
| `use_item` | acting | `use-item` |
| `advancement_tab` | screen | nothing |
| `close_window` | screen | nothing |
| `craft_recipe_request` | screen | nothing |
| `displayed_recipe` | screen | nothing |
| `edit_book` | screen | nothing |
| `enchant_item` | screen | nothing |
| `name_item` | screen | nothing |
| `recipe_book` | screen | nothing |
| `select_bundle_item` | screen | nothing |
| `select_trade` | screen | nothing |
| `set_beacon_effect` | screen | nothing |
| `set_slot_state` | screen | nothing |
| `update_sign` | screen | nothing |
| `window_click` | screen | nothing |
| `chat_command_signed` | words | nothing |
| `chat_command` | words | `answer` |
| `chat_message` | words | nothing |
| `chat_session_update` | words | nothing |
| `custom_click_action` | words | nothing |
| `message_acknowledgement` | words | nothing |
| `tab_complete` | words | nothing |
| `change_gamemode` | tool | nothing |
| `debug_subscription_request` | tool | nothing |
| `generate_structure` | tool | nothing |
| `lock_difficulty` | tool | nothing |
| `pick_item_from_block` | tool | nothing |
| `pick_item_from_entity` | tool | nothing |
| `query_block_nbt` | tool | nothing |
| `query_entity_nbt` | tool | nothing |
| `set_creative_slot` | tool | nothing |
| `set_difficulty` | tool | nothing |
| `set_test_block` | tool | nothing |
| `spectate` | tool | nothing |
| `test_instance_block_action` | tool | nothing |
| `update_command_block_minecart` | tool | nothing |
| `update_command_block` | tool | nothing |
| `update_jigsaw_block` | tool | nothing |
| `update_structure_block` | tool | nothing |
| `chunk_batch_received` | session | nothing |
| `client_command` | session | nothing |
| `configuration_acknowledged` | session | nothing |
| `cookie_response` | session | nothing |
| `custom_payload` | session | nothing |
| `keep_alive` | session | nothing |
| `ping_request` | session | nothing |
| `player_loaded` | session | nothing |
| `pong` | session | nothing |
| `resource_pack_receive` | session | nothing |
| `settings` | session | nothing |
| `tick_end` | session | nothing |

## Record: what a click reaches (spec-0147 U3)

**Read site**: the pinned client jar (sha256 `1473c9489ac50fda3c435049a76a70d61a10b8610db27f5ba9d8756b686cd3bd`) named through the pinned client mappings (sha1 `031a68bebf55d824f66d6573d8c752f0e1bf232a`), and the pinned server jar (sha256 `f83b8e093865806f931c7e34aae41b177d4c076335263dd124c75d6d65dd1726`, its inner `server-1.21.11.jar`) named through the pinned server mappings (sha1 `5621e9253f05fd57872bbe7f8ddf5f9a7d525955`), read with `javap -p -c -constants`.

| What the game does | Read site |
|---|---|
| the client picks what a click lands on once a frame, the same pick for a use and a blow | `GameRenderer.pick(float)` → `LocalPlayer.raycastHitResult(float, Entity)`, the result kept as `Minecraft.hitResult` |
| with no `minecraft:attack_range` on the held stack, the pick is made at `blockInteractionRange()` for a block and `entityInteractionRange()` for an entity | `LocalPlayer.raycastHitResult(float, Entity)`: `DataComponents.ATTACK_RANGE` read off the main hand; absent, or its own pick a miss, `LocalPlayer.pick(Entity, double, double, float)` with `Player.blockInteractionRange` and `Player.entityInteractionRange` |
| the block ray is cast to the greater of the two ranges and stops at the first block outline; an entity is kept only when its hit is strictly nearer than the block hit | `LocalPlayer.pick(Entity, double, double, float)`: `Math.max`, `Entity.pick(double, float, false)`, `ProjectileUtil.getEntityHitResult` with `EntitySelector.CAN_BE_PICKED`, kept when `distanceToSqr` is below the block hit's |
| a hit farther from the eye than its own range is a miss: an entity met first beyond the entity range lands on nothing, not on the block behind it | `LocalPlayer.filterHitResult(HitResult, Vec3, double)`: `Vec3.closerThan` fails → `BlockHitResult.miss` |
| the two ranges default to 4.5 and 3.0 | `Attributes`: `block_interaction_range` registered with default `4.5`, `entity_interaction_range` with `3.0`; `Player.DEFAULT_BLOCK_INTERACTION_RANGE` `4.5f`, `DEFAULT_ENTITY_INTERACTION_RANGE` `3.0f` |
| the server holds a use and a blow on a block to the block range plus 1.0 from the eye | `ServerGamePacketListenerImpl.handleUseItemOn` and `ServerPlayerGameMode.handleBlockBreakAction`: `Player.isWithinBlockInteractionRange(BlockPos, 1.0)` |
| the server holds a use on an entity to the entity range plus 3.0, and a blow to the held stack's attack range plus 3.0 | `ServerGamePacketListenerImpl.handleInteract` → `ServerboundInteractPacket.isWithinRange(ServerPlayer, AABB, 3.0)`: `Player.isWithinEntityInteractionRange(AABB, double)` for an interact, `Player.isWithinAttackRange(AABB, double)` for an attack |

So the bound a click is held to is the client's, which is the tighter: 4.5 blocks to a block and 3.0 to an entity, from the eye to the point the ray meets, for a use and a blow alike, standing or seated (`vehicles-animals-and-targets.md` §15). `crosshair::BLOCK_INTERACTION_REACH` and `crosshair::INTERACTION_REACH` are those two defaults, and `compiler::click` measures each from the eye to the box's nearest point, the point an aim through it meets.

**Unsupported, and stated so**: a blow made with a stack that carries `minecraft:attack_range` is picked by that component's own range (`AttackRange`), which is not read here, and the pinned game's spears carry it by default. `compiler::click` proves no reach for such a blow.

## Record: what a step can change in the world (spec-0147 U2)

**Read site**: the pinned server jar and mappings named in the record above, read with `javap -p -c -constants`; the classes overriding `Item.use` enumerated from the mappings (every class with `use(Level, Player, InteractionHand)`: 29).

**A use on a block** — the `block_place` input — **places and breaks nothing for an adventure-mode player whose stack carries no `can_place_on`**, for every item. `ServerPlayerGameMode.useItemOn` runs the block's own `useItemOn` and `useWithoutItem`, then `ItemStack.useOn`, which returns `PASS` before `Item.useOn` runs when the player's `Abilities.mayBuild` is false and `ItemStack.canPlaceOnBlockInAdventureMode` is false. Every item's `useOn` — a block item's placing, a hoe's, an axe's, flint and steel, bone meal, a brush — is behind that one test. What the block's own `useItemOn` and `useWithoutItem` do is the block's own state, an entry.

**A use in the air** — the `use_item` input, which the client also sends after a use on a block or a body that `PASS`es — runs `Item.use`. Of the 29 classes that override it:

| Class | What its `use` does to a block |
|---|---|
| `PlaceOnWaterBlockItem` (`minecraft:lily_pad`, `minecraft:frogspawn`, read from `Items`) | **places its block** on the water it is aimed at: it calls `BlockItem.useOn` on the cell above the fluid hit directly, past `ItemStack.useOn`, and `BlockItem.place` reads no ability. An adventure-mode player with no `can_place_on` places it |
| `BucketItem`, `SpawnEggItem` | acts on the block it is aimed at only when `Player.mayUseItemAt` holds (`Abilities.mayBuild`, or the stack's `can_place_on`) |
| `BoatItem`, `BottleItem`, `BowItem`, `BundleItem`, `CrossbowItem`, `EggItem`, `EmptyMapItem`, `EnderEyeItem`, `EnderpearlItem`, `ExperienceBottleItem`, `FireworkRocketItem`, `FishingRodItem`, `FoodOnAStickItem`, `InstrumentItem`, `Item`, `ItemStack`, `KnowledgeBookItem`, `LingeringPotionItem`, `SnowballItem`, `SplashPotionItem`, `SpyglassItem`, `ThrowablePotionItem`, `TridentItem`, `WindChargeItem`, `WritableBookItem`, `WrittenBookItem` | calls no write of a block in `use` itself (its `Level` calls are reads, sounds, game events and entity spawns) |

So the statement spec-0147 §2.2 rested on is read for a use on a block, and does not hold for a use in the air: a performed step that uses a lily pad or frogspawn places a block. spec-0147 §2.2 is changed to refuse such a step (`DW1160`). The items are data read from the jar, not a list written here: `crates/dsl/data/item-use-places-block-1.21.11.json`, written by `tools/maintenance/extract-item-use-places-block.py` by two methods that must agree — a dumper that asks every registered item whether it is an instance of `PlaceOnWaterBlockItem` (`minecraft:frogspawn`, `minecraft:lily_pad`, of 1505), and the `javap -v` reading of `Items`' static initialiser for the items registered through a method handle that constructs that class.

What an entity a use in the air launches does to a block where it lands is read in the record of spec-0148 U9 below, for the hooks a block's own state is set by.

## Record: a blow on a block

**Read site**: the pinned server jar and mappings named in the records above, read with `javap -p -c -constants`: `ServerPlayerGameMode.handleBlockBreakAction`, `Player.blockActionRestricted`, `GameType.isBlockPlacingRestricted`.

**A blow on a block reaches nothing in a delve.** `handleBlockBreakAction`, for `START_DESTROY_BLOCK` (`block_dig` 0), refuses a cell beyond reach, above the build height or where `mayInteract` fails, breaks at once in creative, and then returns — sending the block back, logged `block action restricted` — when `Player.blockActionRestricted` holds; only after that does it call `BlockState.attack`, the block's own answer to a blow (`BlockBehaviour.attack`, which the block-behaviour table's `strike` rows name). `blockActionRestricted` is false outside adventure and spectator; in adventure it holds unless the player may build or the main hand's stack carries a `can_break` that admits the block, and an empty hand is restricted. A delve's player is in adventure mode, builds nothing, and no stack a campaign writes carries `can_break` (a component of a class other than `none`, `DW1149`). So a strike on a block runs no block's answer, and the alphabet has no step for it: a blow on a block waits, with breaking and placing, for content that writes the world (spec-0147 §2.3).

## Record: what a launched entity does where it lands (spec-0148 U9)

**Read site**: the pinned server jar and mappings named in the records above, read with `javap -p -c`: `Projectile.onHitBlock`, `AbstractArrow`, `AbstractWindCharge.explode`, `WindCharge.explode`, `BreezeWindCharge.explode`, `Level$ExplosionInteraction`, `Explosion.canTriggerBlocks`, and every class of `net.minecraft.world.level.block` that declares `onExplosionHit(BlockState, ServerLevel, BlockPos, Explosion, BiConsumer)`.

A launched entity reaches a block's own hooks three ways, and the behaviour table measures each as an input (`tools/maintenance/dump-block-behaviour.py`, `INPUTS`):

| Where it lands | The hook | The table's input |
|---|---|---|
| on the block (an arrow, a trident, a snowball, an egg, a potion, a wind charge) | `BlockBehaviour.onProjectileHit`, which `Projectile.onHitBlock` calls on the state hit | `shot` |
| lying in the block's shape (an arrow) | `BlockBehaviour.entityInside`, which counts the bodies in the shape | `touch`, with the bodies it counts (`arrow` for a wooden button) |
| a wind charge's burst near the block | `BlockBehaviour.onExplosionHit`: `WindCharge.explode` and `BreezeWindCharge.explode` explode with `Level.ExplosionInteraction.TRIGGER`, the interaction `Explosion.BlockInteraction.TRIGGER_BLOCK` answers, for which `Explosion.canTriggerBlocks()` is true; `BlockBehaviour.onExplosionHit`'s own default removes nothing under it | `burst` |

The classes that declare `onExplosionHit`: `AbstractCandleBlock`, `BeehiveBlock`, `BellBlock`, `ButtonBlock`, `CreakingHeartBlock`, `DoorBlock`, `FenceGateBlock`, `LeverBlock`, `TrapDoorBlock`. The measure finds a write of a block from the hook in 103 blocks — every button, door, trapdoor, fence gate, lever and candle; the bell, the beehive and the creaking heart set none of their own blocks from it. What each sets is the `sets` table above; the candles' `burst` is entered `unread`, as their other inputs are.

So the jar lets a burst set a lever, a button, a door, a trapdoor and a fence gate a hand opens, and the table enters `burst` from that reading. A run on the pinned server says less: a wind charge burst at a lever, a button and a trapdoor in a world with `mob_griefing false`, as a delve sets it, changed none of them (*What a trial's test body can do*, U8). The table keeps the jar's reading, which can only say more than the game does, since §7.3 reads a burst only at its worst. A burst is never an act the path performs, and it is no reason a block is not an entry: its row is read. A block whose `burst` row stands `unread` is no entry (spec-0148 §7.3).

## Trials: the play run on the game

A **trial** runs one play on the pinned game: `delvec build` writes a test from the play, and `delvec trial` runs it on a server of its own, with one test body that does each input as the document writes it, from the story state the build proved in front of the play. That state is made step after step, and what each step starts — a late write, a scene, a walk — has run out before the next step is made, so a trial takes as long as those run together. A scene the delve's own tick starts from what the steps wrote is waited out too, before the next step and before the play. Until the play begins nothing hurts the body but what no effect lessens (the void, a `kill`): a wave an earlier step let out meets an armed party in play, and here a body that only waits. From the play's first step on it is hurt as a player is. The body is a delve's player (adventure mode, the class the path takes, the items it holds there). The verdict is kept in the campaign's `.out/trial-ledger.json` against the play's premise, the test's bytes and the pinned game; a premise is **tried** when that ledger holds a green verdict for what the build holds now. Tried is tested from one state, never proven: an attempt half made, another order or a second player is the bot's and the playtest's.

**Run it** after a build whose `premises:` line shows an untried premise: `delvec trial <campaign> --build <out>`. It runs only what is due — a play whose verdict still matches is kept — and needs Docker and `EULA=TRUE`. `--status` runs nothing and prints each premise's state; `--all` runs every trial again.

**What the body does for each input.** `go`: it is put at the stance (a mounted `go` moves the vehicle, with the body in it). `look`: it turns to the target. `hold`: the stack is put in the selected slot. `use-item`, `use-block`, `use-body`, `strike-body`, `mount`, `drop`: the game's own input, made with the main hand, the body first turned to what it acts on. `dismount`: a crouch for one tick. `sneak`, `jump`: the body's own. `wait`: the game runs. A granted step makes no input: a granted `go` puts the body there, a granted act hands its `yields`. **Two inputs no trial can make**, refused at `delvec validate` (`DW1164`): a `use-item` held `for` ticks (nothing releases a held use) and a `jump` in the saddle (the body jumps on its own legs, never the vehicle's). Grant the first, or have the content answer an input a trial can make, or rest the claim on a condition the engine derives. **A blow lands at the strength the hand has when it is struck**: the trial strikes in the tick after it sets the hand, so a sword lands at about a fifth of its full blow — content that needs a full blow is not answered.

**Reading a row.** Green: the condition held within `within` ticks of the last step. Red names the play, the step as you wrote it (`steps/2: use-item minecraft:axolotl_bucket`), what was awaited, whether the game took each input, the game's own sentence and the server log's path. Not judged (`DW1177`, `DW1178`) says nothing about the play: the engine or the machine failed, and the next `delvec trial` runs it again.

| Red | What it means | Repair |
|---|---|---|
| `DW1168` | the outcome, or a stated `yields`, did not follow; or a `mount` did not seat the body, a `dismount` did not unseat it, a stack named was in no slot, the body died | make the content answer the input the outcome rests on (the row names the step its window followed, and the first input the game did not take only as an observation); or restate the steps as a player makes them; or raise `within`; or grant a step that takes skill, luck or a creature's choice; or rest the claim on a condition the engine derives |
| `DW1169` | a cell near the play changed that no input sets | move what the play does away from the world, or make the change the story's own effect |
| `DW1170` | the condition already held before the first step | tighten the condition, or the `given`, until the play is what makes it true |

A red trial is repaired in the campaign, never by running it again, editing the ledger or `--stage-anyway`: a change to what the play reads moves its key, and the next `delvec trial` runs it. Nothing about a trial is a question to a person.

## The bot: the play made by a client on the shipped server

On a release candidate the bot ladder walks every exported path, and at each play a client makes every step the way a player's does: it walks the proven leg to each stance, turns to the target, holds what the step says and sends the input. Nothing is applied by command but a step that says `granted`. After the last step it reads the play's `then` on the server; the step after the play passes on the engine's own completion of what the play is for. The engine's own acts — a reach, a press, a trigger, a lapse, a `when` objective's rows, a ride, a gathered use on a body — are made the same way.

**Each step ends in one of five words**: **performed** (the game's state shows it took the input: the body stands there, faces there, holds that, sits in that, crouches, dropped one, the ticks passed), **received** (the server acknowledged a use in the air or on a block; nothing says what it did with it), **sent** (a use of or a blow on a body, a jump: the game says nothing back), **granted**, or **failed**. Steps after a failed one are **not made**. A play is **performed** when no step failed and the `then` held; it is never granted whole. A performed play is neither proven nor tried: the build proves, the trial tries, and the bot's run reaches neither.

**A sneak in the saddle is refused at the run.** The pinned game unseats a rider whose sneak is set, so a `sneak` held while mounted, or a `mount` while a sneak is held, is a dismount the play does not state. The build does not refuse either yet; the bot refuses the step by name (*refused*) before sending anything. Write the `dismount`, or release the sneak before the `mount`.

**Reading a failed play.** Its row in the run report's `plays` names the play, the step by its index as you wrote it, and one finding:

| Class | What happened | Whose | Repair |
|---|---|---|---|
| *given* | a `given` term did not hold in front of the play | the engine's | none in the campaign: record it as an engine limit |
| *leg* | the body could not walk to the step's stance | the engine's | none in the campaign: record it |
| *target* | what the step acts on is not there | the engine's | none in the campaign: record it |
| *pick* | from where the body stands, the click lands on something else first, named | the engine's | none in the campaign: record it |
| *input* | the game did not take the step as written: the hand, the seat, the sneak, the drop | the engine's | none in the campaign: record it |
| *yield* | a step's `yields` was not in the body's hands within 20 game ticks after it | the campaign's | make the content leave the stack, or state the `yields` it leaves |
| *outcome* | every step was made and the `then` did not come true in its window | the campaign's | make the content answer the inputs that ended received or sent; restate the steps as a player makes them; raise `within` |
| *refused* | the server refused a granted step's command, or the step is one the bot does not make | the toolchain's | a sneak in the saddle: restate the step; otherwise record it |

A *yield* or *outcome* red where the trial was green means the play held for a test body made by the server's own functions from the state the build established, and did not for a client after walking there: the state the walk leaves, the input a client makes and the server that ships are the three things that differ. The staging gate joins the bot's verdict to the trial's (`docs/reference/tools.md`, `staging-gate.py`).

On a party run each play's row also lists `members`: for every member present, what the `then` reads on that member and how many of each yielded item it holds. Nothing a campaign states says what a play leaves for a member who did not make it, so these are reported, never judged.

## Record: an `execute store` across a fork that runs nowhere

`execute store success score <h> <o> run execute on vehicle run …` stores nothing when the executing body has no vehicle: the fork `on vehicle` selects no entity, the `run` never executes, and the score is left as it was — unset, if it had no value. Read on the pinned image: the gallery's trial of `play/land-the-spark` read its dismount by that form, and with the body on foot PackTest reported `Expected #ride_4 to have a score on dw.trial on tick 178` on each of three runs. A read whose answer may be "nowhere" sets its score first and raises it under the fork (`trial::pack::riding`; `the_ride_read_says_on_foot_when_there_is_no_vehicle`).

## Record: what a trial's test body can do (spec-0149 §2, U1 to U9)

A play's trial (spec-0149) runs one PackTest test, by one test body, on the instrument the PackTest ladder already uses: the toolserver image `versions.toml` pins (`[images.toolserver]`), which is the pinned 1.21.11 jar under Fabric with PackTest 2.4.0. `validation/packtest-run.sh --trial <name>` runs the trial pack `<tree>/trials/<name>/` alone over the shipped `datapack/`.

**Read site, the source**: PackTest's repository (`misode/packtest`, MIT) at commit `501ed33b326941c2edf62b09a8d154e688448426` (`v2.4.0 for 1.21.11`; `gradle.properties` states `mod_version=2.4.0`, `minecraft_version=1.21.11`): `README.md`, `commands/DummyCommand.java`, `commands/AssertCommand.java`, `dummy/Dummy.java`, `PackTestFunction.java`, `mixin/LogTestReporterMixin.java`, `mixin/GameTestServerMixin.java`, `mixin/PlayerListMixin.java`.

**Read site, the runs**: hand-made trial packs (not kept), each run by `validation/packtest-run.sh --trial` over the gallery build on the pinned image: six runs of readings, whose logs and test texts are kept under `tools/tests/fixtures/trial-logs/readings/`, and one run of each scratch trial below. A reading prints its value with `say`, which the server logs as `[Not Secure] [Dummy<n>] R <key>=<value>`.

**U1 — the pinned jar is the source read.** What ties them, and what does not:

- `versions.toml` `[packtest]` pins the jar by URL and SHA-1 (`7c9f83f1673209abb1d5262dd69583e61c85cbd2`, SHA-256 `1ef60b538052374e2bfbd5232d916c07cf5dd87b778e02e8f817e1d99faa1f0c`); `validation/Dockerfile.toolserver` verifies that SHA-1 when it bakes the image, and the jar inside the pinned image digest reads the same SHA-1 (`docker run --entrypoint sha1sum` of `/opt/delvewright/mods/packtest.jar`).
- Nothing ties the jar's bytes to the commit: the repository carries no tag for 2.4.0 (its tags pass from `v2.3.0` to `v2.5.0`), and the jar was not rebuilt from the source. Read instead: the jar's 51 top-level classes are exactly the 51 source files at `501ed33` (at `v2.3.0` the source also holds `TestCommandMixin`, which the jar lacks); its `packtest.mixins.json` is byte-identical to the commit's; its `packtest.accesswidener` is the commit's with the names remapped to intermediary; its `fabric.mod.json` is the commit's with `${version}` filled as `2.4.0`; the two commits between `v2.3.0` and `501ed33` that change code are in it (`TagLoaderMixin` carries the shadowed `directory` field, `BlockPredicateArgumentMixin.getCursor` is static and takes a `HolderLookup`); `v2.5.0` is the next commit's port to a 26.1 snapshot. The `DummyCommand` error strings in the jar's constant pool are the source's.
- Every row below that a trial uses was run once on the pinned image, and each ran as the source reads.

| What | What the source says | Site | Run |
|---|---|---|---|
| a test's body | `# @dummy` spawns a fake player and makes it `@s` for every line | `PackTestFunction.run`, `Dummy.tick` | read |
| its game mode | survival: `Dummy.create` calls `changeGameModeForPlayer(GameType.SURVIVAL)` | `Dummy.create` | read: spawned in survival, not adventure, on a server whose `MODE` is adventure |
| a line | consecutive lines run in one tick; an `await` is retried every tick until it holds; `await delay <t>` idles | `PackTestFunction.Step.register` | read: two lines in one tick read the same game time; `await delay 5t` moved it by 5; an `await` on a score a function set 7 ticks on passed in the tick it was set |
| what fails a test | an `assert`, an `await` at its timeout, or `fail`; an ordinary command that errors does not | `PackTestFunction.Step.register` | read (U2) |
| a failing line does not end the test | — | — | **read, not in the source as read**: the lines after a failing `assert` or `fail` run, in its tick and after an `await delay`; a later failing line replaces the failure that is reported; an `await` that does not hold in the tick after a failure ends the test with the failure already recorded. So a test whose first failure must be the one reported stops itself: every check sets a stop score before it fails, and every later line is skipped while it is set |
| what a failure prints | `<test id> failed on line <n>! <message> on tick <t>` at `ERROR`; an optional test's as `(optional) … failed on line <n>! …` at `WARN` | `LogTestReporterMixin.onTestFailed` | read: `Expected #u2_never to have a score on dw.trial on tick 0`; an `await` at its timeout: `Expected dwtrial chat probe in chat, but got no messages on tick 902`; `fail`: the message given, then `on tick <t>` |
| the exit status | failed required tests plus resources that failed to load; 1 when no test loaded | `GameTestServerMixin.onServerExit` | read: one required failure and one optional failure exited 1 |
| how many tests run | — | — | read: the server runs one test more than the pack ships, with no dummy and no name in the log (`Loaded 3 tests`, then `4 tests are now running`, `All 4 required tests passed`); the summary counts it, the load check's `Loaded N tests` does not |
| where a test stands | a random column inside the world border | `GameTestServerMixin.startTests` | read (U9) |
| directives | `@timeout` (default 100), `@skyaccess`, `@environment`, `@optional`, `@template`, `@dummy` | `README.md`, `PackTestFunction.getTestData` | read: `@timeout`, `@skyaccess true`, `@optional`, `@dummy` |
| `dummy <d> use item` | `useItem` with the main hand's stack, then the off hand's; an error when neither consumes the action | `DummyCommand.useItem` | read: a snowball thrown, one fewer in the hand; an empty hand errors |
| `dummy <d> use block <pos> [<dir>]` | `useItemOn` at `<pos>` on the face (default `up`), main hand then off hand | `DummyCommand.useBlock` | read: an empty hand pulled a lever |
| `dummy <d> use entity <e>` | `interactAt` then `interactOn`, main hand then off hand | `DummyCommand.useEntity` | read: a bucket on a cow came back a milk bucket; a boat, a saddled tamed horse and a saddled pig each seated the body. On an `interaction` box the use is taken and recorded, and no `player_interacted_with_entity` is granted: the game grants it where it handles the client's packet, and a dummy sends none |
| `dummy <d> attack <e>` | `Player.attack`; no reach is asked | `DummyCommand.attackEntity` | read: a fist took 1 of a pig's 10 |
| `dummy <d> mine <pos>` | `destroyBlock` | `DummyCommand.mineBlock` | read: the block broke |
| `dummy <d> sneak <bool>` | `setShiftKeyDown`; an error when already so | `DummyCommand.sneak` | read: the `is_sneaking` flag reads true from the next tick, false again after `sneak false` |
| `dummy <d> jump` | `jumpFromGround`; an error when not on the ground | `DummyCommand.jump` | read: rose a block in 3 ticks |
| `dummy <d> drop [all]` | drops one, or the stack | `DummyCommand.dropMainhand` | read: 3 sticks left 2, then 0; the item is in the world in the same tick |
| `dummy <d> selectslot <n>` | an error when already selected | `DummyCommand.selectSlot` | read: `selectslot 3` reads `SelectedItemSlot` 2 |
| conditions of `assert` and `await` | `block`, `data`, `entity`, `items entity`, `items block`, `predicate`, `score`, `chat` | `AssertCommand.register` | read: each passed once, but `chat`, which no trial uses: an `await chat` for a `say` of the same tick timed out |

**A body cannot be hurt in its first ticks.** `kill @s` and `damage @s 1000 minecraft:out_of_world` five ticks after the body spawned left it at full health with no death counted (`kill` still reads as a success); 125 ticks after, `kill` killed it (`Dummy<n> was killed`, the `deathCount` score 1).

**U2 — an erroring line.** An ordinary command that errors does not fail the test (a `dummy … selectslot 1` on the selected slot, then the next line ran and the test passed). `execute store success` reads 0 for a `dummy` line that errors (preset 7, read 0, for `selectslot` and for `use item` with empty hands), `execute store result` reads 0 for it, and `store success` reads 1 for a `use item` the game took.

**U3 — a teleported body.** A body teleported into a stone pressure plate's cell powers it from the next tick, not the tick of the teleport; into a tripwire's cell, the same; onto redstone ore, lights it the next tick. A teleported body reads `OnGround` and jumps in the tick of the teleport, one and five ticks later — and also when teleported three blocks up into open air: a teleport does not clear the ground flag, so `jump` on foot holds, and a jump straight after a teleport does not prove there is ground under the body.

**U4 — a sneak unseats.** `dummy … sneak true` unseats a rider of a boat, a saddled tamed horse and a saddled pig: still seated in the tick of the sneak, on foot one tick later.

**U5 — a strict copy at rest.** `clone … strict` laid a copy equal to its source in the same tick, and the copy held still for 20 ticks in open air: a floating sand block, a floating water source, a lit lever beside an unlit lamp, a lone door's lower half and a chest stayed as laid, and two strict copies of one source stayed equal to each other. A plain `clone` of the same source did not hold (the sand fell, the water flowed, the lamp lit, the half door broke). The trial's own kind of box — stone, a water pond, air, laid by `fill` — compared equal to its strict copy at 0, 20 and 60 ticks. A source laid by `setblock … strict` did change: its chest, half door and floating water were gone after 20 ticks, which is what the control is for.

**U6 — a blow in the tick after the hand changed.** An iron sword put in the hand after 40 ticks of a stone held, against a husk of 100 health: struck in the same tick, the husk lost 0.95; struck one tick later, 1.15; with the sword held 40 ticks, 5.91. A blow struck right after the hand changes lands at a fifth of its strength.

**U7 — when the first line runs.** Over the gallery: the pack's `load` function ran at game time 0; `#placed dw.sys` read 1 at game time 3; a test's first line ran at game time 6 with `#placed` already 1. The test server runs its ticks unthrottled: twelve tests declaring 9,600 ticks finished in 3 seconds of wall time, so a budget at 20 ticks a second bounds it from above.

**U8 — a wind charge's burst does not set a lever in a delve.** Thrown by the body at a wall lever, at a floor lever, button and trapdoor beside the block it struck, and summoned moving at a block beside a lever (with `mob_griefing` set true for that one): no lever, button or trapdoor changed in 20 ticks. The gallery sets `mob_griefing false`. Read instead: a `dummy … drop` of a stick, the body facing three oak pressure plates in a row, powered the plates two and three cells ahead within 30 ticks, and the plate one cell ahead stayed off. A splash bottle of water thrown at two lit candles put neither out.

**U9 — where a test stands, and what the delve does to its body.** The server logs `<n> tests are now running at position <x>, -59, <z>!`; five runs stood at five random columns millions of blocks from the origin (`7025789, 5512322`; `13316591, -19294748`; `-7118313, -5143616`; `7234843, 1737500` among them), the world border at its default 59,999,968 (no `worldborder` line in the gallery's datapack). A test's origin is air, with a barrier block under it and air under that, at y = -59, so the column is below any layout a delve builds over its void. The delve's own per-player functions act on a test body as on a joining player: the gallery's `tick` runs `join_place` for every player without `dw_joined`, so one tick after it spawned the body stood at the gallery's join point `15 67 2`, tagged; a test that acts at its own column brings the body back in the tick it acts.

**The pour, by a body in survival and in adventure** (spec-0149 §2, criterion 7). One scratch trial, the pond carry's pour in the test's own column: a 3 × 3 pond, the body at its edge facing the pond's floor, an axolotl bucket in the main hand, `dummy @s use item`, and a latch that holds when an axolotl stands in the pond's box within 40 ticks. Left in survival (the pack's `gamemode adventure @s` and its mode assertion absent), the game took the input (`store success` 1) and the creature stood in the pond: the test passed. Put in adventure and asserted there, the game did not take the input (`store success` 0) and the latch lapsed: `failed on line 44! Expected #latch dw.trial to match 1, but got 2 on tick 63`. The bucket reading (`docs/reference/fishing-buckets-and-cat-coats.md` §2) holds for the adventure body and answers the other way for the body PackTest spawns. Logs: `tools/tests/fixtures/trial-logs/carry-survival.out` and `carry-adventure.out`.

**The recorded trial logs.** `tools/tests/fixtures/trial-logs/<name>.out` is the whole output of one `validation/packtest-run.sh --trial` run (the script's own lines and the server's, colour codes kept, the host's engine path written `<engine>`); `<name>.json` beside it holds its provenance: the perturbation, the test's text, its line table (each line that can fail, with its phase, code and arm), the instrument, the engine revision, the command, the exit status, the wall time and the log's SHA-256, and what the log shows. The scratch trial puts §3's phases in the test's own column (the body is not a gallery play's), makes its first failure final by a stop score, and is varied by one named perturbation a log:

| Log | Shows | Exit |
|---|---|---|
| `carry-survival` | green | 0 |
| `carry-adventure` | `DW1168`, `then` did not hold | 1 |
| `carry-yield` | `DW1168`, a stated yield not held | 1 |
| `carry-slot` | `DW1168`, a stack in no slot | 1 |
| `carry-mount` | `DW1168`, a mount did not seat the body | 1 |
| `carry-dismount` | `DW1168`, a dismount did not unseat it | 1 |
| `carry-died` | `DW1168`, the body died | 1 |
| `carry-watch` | `DW1169`, a watched cell changed | 1 |
| `carry-already` | `DW1170`, `then` held before the first step | 1 |
| `carry-mode`, `carry-given`, `carry-item`, `carry-stands`, `carry-target`, `carry-control` | `DW1177`, each arm of phases 5, 7 and 8 | 1 |
| `carry-refused` | `DW1178`, a resource refused at load (`load check: REFUSED function dwtrial:broken`) | 2 |
| `carry-notest` | `DW1178`, no test of the pack loaded: PackTest's own extra test passed (`All 1 required tests passed`), and only the load check (`0 of the 1 shipped test(s)`) refuses | 1 |
| `carry-hang` | `DW1178`, a run stopped by the watch (`--timeout 60`) | 124 |
| `carry-nostart` | `DW1178`, a server that never started (a heap ceiling under the image's initial heap) | 1 |

One log is a gallery play's, not the scratch trial's: `spark-strike-unanswered` (exit 1) is the spark play tried with the Tide Spark's strike function taken out of a scratch copy of the gallery's content, its record holding the play's own line table. It shows what a red outcome row names: `DW1168` at the play's last step, after which the window opened (`then did not hold in its window after this step; the game did not take every input`), with the first input the game did not take, a carrot wave no run consumes, said in PackTest's sentence and not named as the cause.

No log of a server that ran out of heap is recorded: the gallery ran its trial at a 1G ceiling, and a ceiling under 1G stops the JVM before it starts (`carry-nostart`).

A refused trial-pack function named by the pack's `minecraft:tick` tag takes the whole merged tag down (`Failed to load tag minecraft:tick - Missing references`), the delve's own tick with it: `#placed` never reached 1, and every test awaiting it timed out. The load check names both refusals.
