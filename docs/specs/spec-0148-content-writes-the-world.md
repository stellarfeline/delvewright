# spec-0148: Content writes the world — an authored command that writes blocks, bodies, holdings or harm is read exactly where its target is named, its value is literal and its firing is certain, is bounded by a frame inside which every proof assumes the worst on both sides where it is not, and is refused only where neither can be said; a lever is read by a condition; and every claim is proven again on the world as written

- **Status**: Proposed
- **Depends on**: ADR-0041 (Draft), whose sixth step this is: §4.3 (*Read*, *Bounded*, the registry tables), §4.4, §4.5, §4.8, §4.10 and §8 step 6. spec-0144, whose walk, names, write classes and `run` effect it reads and whose one rule for a write of the proof model it replaces. spec-0145, whose condition, atom table and three gate views it builds on. spec-0146, whose signal rule, entry class and account of what a cell may hold it widens to authored writes. spec-0147 (plays, ADR-0041 step 3), which is on `main` and on which this step stands: §3.1 states where the line against a play falls and §3.2 what spec-0147 handed this step. It needs nothing of trials (step 4).
- **Ground**: written against `feature/content-writes-the-world` at `4a58ec19f` (`dsl 0.91.0`, exported-path format 20), read for: `compiler::authored` (`function::Judge`, `WriteClass`, `names`), `compiler::writes` and `crates/delvec/data/command-writes-1.21.11.tsv`, `crates/delvec/data/commands-1.21.11.json`, `compiler/plan/path/region.rs` (`RegionWrite`, `effect_writes`, `dated_writes`, `RegionEvent`, `EditFiring`, `edit_events`, `firing_of`), `compiler::sculk` (`Write`, `runtime_writes`, `possible`, `free_body_reach`), `compiler::signal`, `crates/dsl/src/world_edits.rs` (`EditApplied`), `crates/dsl/src/lethal.rs` (`LethalVolume`, `DamageKind`), `compiler/emit/lethal.rs`, `compiler/emit/world.rs` (`sealing_commands`), `compiler/emit/functions.rs` (the forceload span, `max_block_modifications`), `compiler::teleport`, `compiler::pressable`, `compiler/nav/{shutmodel,lethal,hazard,trap,respawn,shot,movement}.rs`, `compiler::condition` and `crates/delvec/data/condition-atoms-1.21.11.tsv`, `crates/dsl/data/block-behaviour-1.21.11.tsv`, `crates/dsl/data/redstone-1.21.11.tsv`, `crates/dsl/data/support-1.21.11.tsv`, `crates/dsl/data/support-bases-1.21.11.tsv`, `crates/delvec/data/block-entities-1.21.11.tsv`, `crates/delvec/data/entity-bodies-1.21.11.json`, `crates/delvec/data/entity-engagement-1.21.11.json`, `crates/dsl/data/peaceful-despawn-1.21.11.json`, `docs/reference/authored-content.md`, `docs/reference/doors-by-hand.md`; ADR-0041; spec-0039, spec-0144, spec-0145, spec-0146. Re-read against `main` at `512b9104` (`dsl 0.92.0`, exported-path format 21), once plays had landed, for: spec-0147; `crates/dsl/src/play.rs` (the thirteen step kinds, `DW1160`, `item-use-places-block-1.21.11.json`); `compiler::play`, `compiler::flow::plays`, `nav::play`, `compiler::click`; `emit::effect::body_name_selector` and `authored::names::expand`; `compiler::commands` (`single_entity_violation`); and the records of `docs/reference/authored-content.md` that spec-0147 added — *what a step can change in the world* and *a blow on a block*.
- **What it is for**: a bridge the story lays in one authored line when a task is done, with the far bank proven reachable on the bridge; a vault two levers open, each lever read by a condition and nothing joining it to the door; a boss room whose floor a script sets alight inside a place the campaign declared dangerous. Until this spec an authored command that changes anything a proof reads is refused whole. After it the engine reads what the line writes where that can be said exactly, assumes the worst where it cannot, and proves every declared claim again on the world the content leaves.
- **Research**: no craft question is decided here. Every statement about the pinned game is **[read]** (from data the repository vendors or a record in `docs/reference/`, with the read site) or **[unsupported]** (nothing in the tree establishes it; §14 lists each with the round that owes its reading). Every rule of the engine is **[authored]**.
- **Numbers**: spec `0148`; `dsl_version` `0.93.0`; exported-path format `22`; `DW1171` to `DW1176`, six used (§12); `DW1177` to `DW1185` are returned unused.
- **Non-goals**: a new field of a play, a trial, a premise of any new kind (§3.2 names what spec-0147 handed this step and where each goes); breaking, placing and a blow on a block by a player (§3.2); a block entity's data as a thing content writes (a container's stacks, a sign's text, a spawner's bodies); `place`, `loot`, `fillbiome`, `execute summon`, `execute store` on a block or a body; a member of the party moved alone; an authored stack that carries anything a typed field of the stack owns; a score of the content's own read as a dated write; any change to a campaign in the content repository.

## 1. The rule this step replaces **[authored, under ADR-0041 §4.3]**

spec-0144 §5.3 gave every clause whose write class is `space`, `bodies`, `holdings`, `harm` or `any` one answer: `DW1149`. This step gives it one of three.

- **Read.** The engine says exactly what the clause writes and exactly when. The write enters the proof model as the engine's own writes do, and every claim is proven on the world with it applied.
- **Bounded.** The engine says how far the clause can reach and not what it does or whether it fires: its **frame**. Inside a frame every proof assumes the worst for the claim in hand, on both sides (§5.3). A claim that holds under the worst case is proven with no word from the author; a claim that fails names the frame and the line.
- **Refused.** Neither can be said, and the write reaches a fact some claim rests on. It is refused where it is entered, with the line, the fact and the remedy.

`DW1149` keeps its number and becomes the third answer alone: an authored write that reaches the proof model and is neither read nor bounded. A clause, an enchantment effect, an advancement reward and a stack component classed `any` stay refused as spec-0144 left them, since nothing here reads them. The build prints the count of each standing (§13).

**What is read is decided by the object written, never by the verb.** For each fact the engine already has one account that its own verbs write — where a cell's block comes from, where a body stands, what the party holds, where harm lands — and an authored write enters that account in the form the account already takes. No proof gains an arm for authored content (§11).

## 2. The reading of a line

### 2.1 One reading of a write clause **[authored; the tree read]**

`compiler::authored` gains one pure function over a parse (`CommandTree::parse_line`, spec-0144 §5.1): for each clause whose write class is one of the four facts, its **form**, its **target** and its **value**. Nothing reads a line's text for them.

**The form** is given by `crates/delvec/data/write-forms-1.21.11.tsv`: a row is the path of node names to one clause end, the forms of §4, §8, §9 or §10 a clause ending there may take — more than one where the target decides among them (§8.2: a `teleport` may be `put-body`, `put-party` or `change-own`) — and the arguments that decide its target: argument nodes of the path, `~` for the source's position where the clause names none, `@s` for the executor where it names nobody. Every other argument is its value. `tp` is a `redirect`: it writes nothing itself, and the `teleport` clause it redirects to is read. `strike-here` and `strike` are a `make` its value decides, and no row names them. A clause end of a fact class that no row names has no form and is `DW1149`. A test holds the table to the pinned tree as spec-0145 §4.1's is held: every row is a path the tree holds whose write class is one of the four facts; every row reads at least one clause end; every target argument is an argument node of its path; the clause ends of the four facts, the number a row reads and the number left unread are printed with their denominator. **[read: the paths are those of `commands-1.21.11.json`; at `4a58ec19f` the command write table holds 34 rows of the four facts, which reach 503 clause ends; the table round 2 enters reads 187 of them.]**

**The target** is one of five kinds, read from the argument's own tokens:

| Kind | What it is | Standing |
|---|---|---|
| named | a `{{pos:…}}` or `{{box:…}}` name standing for the whole position argument or arguments; a `{{body:…}}` or `{{caught:…}}` name standing for the whole selector | read |
| offset | a position whose three coordinates are each `~` or `~<integer>`, on a line whose only clause before the write is `execute positioned {{pos:…}}` | read: the named point moved by the written integers |
| selected | a selector the author wrote | read as §8.2 reads a selector |
| computed | a position with `~` or `^` in any other line, or any argument that decides the target and holds `$(` | not read; for Space, bounded by a declared frame (§5.2) |
| literal | a position written as numbers | `DW1171`: a coordinate is the compiler's, and the repair is a name |

**The value** — a block, an entity type with its data, a stack, an amount — is literal when its tokens hold no `$(`. A value that is not literal is not read.

### 2.2 A certain line **[authored]**

A write is leaned on only where the engine can say it fires. Reading stays shallow (ADR-0041 §4.3, "nothing else"): no guard, loop or computed value is followed.

- **A line is certain** when its parse is one clause, the write itself, or the write after the single clause `execute positioned {{pos:…}}` (two clauses of the parse, `execute positioned <pos>` and `execute run`) **[read: that this clause never drops the chain; U5]**; and no line before it in its function is a `return` in any form, conditional or not **[read: that a `return` ends its function and a failed command does not; U5]**; and it is not a macro line.
- **A call is certain** when it is a certain line whose one clause is `function` naming an authored function, written `{{own:…}}` or `<ns>:<path>`, with no arguments, in a function that does not schedule itself. A call under any other `execute` clause, `execute if function`, a call with arguments, a `schedule`, a function tag, an advancement's reward and an enchantment's `run_function` are not.
- **A function is reached certainly from a `run` effect** when a chain of certain calls leads from the function the effect names to it. The `run` effect is itself certain when it carries no `audience` and no `in`, or addresses the party; a `run` addressed to bodies runs once for each one there, and may run for none.
- Every other line is **uncertain**: it is taken to fire or not, at any time from world load on.

**The executor.** A write whose target is `@s` is read by who `@s` is: the selector of the line's own `execute as` clause where it has one; otherwise the executor of its function, which is the join over every way the function is reached — the bundle's own source for a `run` with no audience, nobody for a `schedule`, a member for a `run` addressed to players and for an advancement's reward, the bodies named for a `run` addressed to bodies, the caller's own executor for a plain call and a function tag, anything for an enchantment's `run_function`, `execute on` and `execute summon` **[read: U6, `docs/reference/authored-content.md`]**. A bundle's own source is a member for a party's or one player's bundle and the server's for a scheduled one (`emit::effect::Audience`); this step does not key a `run` to its bundle's source, so it is not read. Where the ways disagree, or the answer is the bundle's or anything, `@s` is not read.

### 2.3 Which refusals of spec-0144 lift, and under what reading

| Refused by spec-0144 as `DW1149` | In this step |
|---|---|
| `setblock`, `fill`, `clone` | read in the forms of §4.1; bounded where uncertain or computed; `DW1149` in the forms §4.3 lists |
| `summon`, `teleport`, `tp`, `kill` and `damage` of a body that is no player, `effect`, `attribute`, `ride`, `rotate`, `data` on an entity, `item` on an entity | read or bounded by §8 for a body the content made; `teleport` of a named engine body and of the whole party read by §8.3; every other write of an engine body is `DW1150` |
| `give`, `clear` | read by §9 |
| `damage` of a player | read by §10 inside a hazard the campaign declared; `DW1174` anywhere else |
| `kill` of a player, `place`, `fillbiome`, `loot`, `enchant`, `recipe`, `experience`, `spreadplayers`, `spectate`, `execute summon`, `data` and `execute store` on a block, `item` on a block, `execute store` on an entity, every clause of class `any` | `DW1149`, with the story's own surface that does it named in the message |
| a stack component, an enchantment effect and an advancement reward of any class but `none` | `DW1149`, unchanged |

## 3. When a write happens **[authored]**

A write has a date only through the story. The engine already dates every effect of every bundle by its root (`plan::firing_of`, `dated_writes`): the step it fires at, and whether the party is forced to cause it. An authored write takes the date of the `run` effect that reaches it, by that rule and by no second one.

| How the write is reached | Its standing | What a proof may lean on |
|---|---|---|
| a certain line, reached certainly from a certain `run` at a root the path is forced through — an objective's or a quest's completion bundle, a `when` trigger that is a consequence, an act the path performs — whose envelope gate the proofs lean on (spec-0145 §5.1) | **read and dated** at that root's step | everything: a way it opens is open on every later leg, a floor it lays is footing, a body it puts somewhere is there, a stack it hands is held |
| the same line under a root the party can skip — a trap's payload, an elective trigger, a shop offer, a death bundle, a `when` trigger over an opaque condition — or under an envelope gate no proof leans on | **bounded by what it writes** | nothing that needs it to act; it is taken to have fired wherever that is worse (§5.3) |
| an uncertain line, whatever reaches it: behind a condition the engine does not read, after a `return`, in a function called conditionally, scheduled, tagged, rewarded by an advancement or run by an enchantment | **bounded by what it writes** | the same |
| a function that schedules itself, so that it runs every tick or on a cadence | every line of it is uncertain | the same; a write it makes is taken to be possible from world load on |
| a computed target | **bounded by a declared frame** (§5.2), for Space and for a body made (a striking one inside a volume the content deals, §10); `DW1149` for every other write of the three facts | nothing; inside the frame the worst is assumed on both sides |
| a function nothing reaches | counted and printed as unreached; its lines are still held to the forms | nothing |

### 3.1 Where the line against plays falls

A change of blocks is never a premise (ADR-0041 §4.3): it is read or bounded, here, and no play states one (spec-0147 §2.2). For the other three facts this step reads only what a command writes and never what content then does; what content then does is a play's to state, and plays are on the tree (spec-0147). So what only an uncertain write provides is refused only where a claim rests on it, by the code that names the claim, with every remedy that exists in the message:

- a way, a floor or a body that only an uncertain write provides, where the story needs it (`DW0311` and its family, `DW0546`, `DW0548`): one remedy, date the write (make the line certain, or move its condition to the event's gate). A play states no change of blocks, and a body as a play's outcome is not in the format (§3.2);
- an objective that waits on something only a script brings about — a creature a routine walks somewhere, a score a mini-game reaches: two remedies, date the write, or state the play whose `then` names the condition the objective waits on, which makes the condition stated and the objective a claim on a premise (spec-0147 §4.1). `DW1157` refuses it as it does today while neither is done;
- a stack the story needs that only an uncertain `give` hands (`DW0204`): two remedies, date the write, or state the act that leaves the stack in the party's hands as a play step's `yields`, which the supply credits (spec-0147 §3.2, §4.2).

A play's premise never stands where this step derives the fact: a condition an entry atom makes derived (§7) is one a play naming it in `then` is refused for (`DW1163`, spec-0147 §3.1), unchanged.

A frame the author declared is the author's word. Nothing in this step proves it, and no trial does: a trial (spec-0149) watches the cells around a play's steps, not a frame, so the release comparison of ADR-0041 §4.9 is what would fail when a cell changes outside it. The build prints every declared frame as unproven (§13), and the staging gate, which refuses a premise untried or red, reads no frame. (Corrected once trials landed: this said the trial of step 4 would hold a frame.)

### 3.2 What spec-0147 handed this step, and where each goes **[authored; the game read where marked]**

spec-0147 §12 names three debts for step 6, and its record of what a step can change names one write of Space a member can make. Each is settled here.

- **A body as a play's outcome** (spec-0147 §3.3) is not taken. This step reads a body where a command puts it (`put-body`, §8.3) and gives the model the body table (§8.1); a body moved by the game's own behaviour under a player's input — a lead, a boat, food held out — is a play's statement, a premise, and this step adds no premise. It stays a debt against ADR-0041 §4.6, and what it waited for from this step is on the branch once round 6 has landed: the body table, and the one account of where an engine body stands that `put-body` writes, which a play's `then.body` would write too.
- **Breaking, placing and a blow on a block** (spec-0147 §2.3) are not taken, because none can happen in a delve. **[read: `docs/reference/authored-content.md`, *what a step can change in the world* and *a blow on a block*: an adventure-mode player's break, place and blow are refused before the block is asked, unless the held stack carries `can_break` or `can_place_on`]** Those two components are of a class other than `none`, refused in every stack (spec-0144 §7) and in a `hand` (§9), and this step admits neither. They wait for the spec that admits them; such a write would enter the one account of §4.2 as a member's write of Space.
- **An asserted leg** (spec-0147 §5.2) is not taken. Every write of a body this step reads enters as the engine verb it agrees with is read — `put-party` as `teleport`, `affect-party` as `give-effect` — so the reach graph credits the line with what it credits the verb with and nothing more; a movement only a bounded write gives is never leaned on (§5.3). It stays a debt against ADR-0041 §6 F1.
- **A lily pad or frogspawn a member places** is taken, by round 7. **[read: the same record; `crates/dsl/data/item-use-places-block-1.21.11.json`]** A use in the air with an item of `PlaceOnWaterBlockItem` places its block on the water it is aimed at with no ability read, so a member holding one from a kit, a loot table, a `give-item` or a `hand` writes the world, and no line of content is behind it. spec-0147 refuses it as a step of a play (`DW1160`); a player needs no play to do it. It is a frame the engine derives (§5.1), entered in the one account of §4.2 like every other.

## 4. Space

### 4.1 The forms that are read **[authored; the tree read; the game's behaviour U3]**

A clause is read in the form its row names when its target is named or offset, its block is a literal block state with no data (`{…}`), and it holds no `$(`.

| Form | The clause | What it writes |
|---|---|---|
| `set` | `setblock <pos> <block>`, bare or with `replace` or `strict` | the cell holds the block |
| `set-kept` | `setblock <pos> <block> keep` | the cell may hold the block or what it held |
| `fill` | `fill <box> <block>`, bare or with `replace` and no filter, or `strict` | every cell of the box holds the block |
| `fill-shell` | `fill <box> <block> hollow` or `outline` | the cells on the box's faces hold the block; under `hollow` the cells inside hold air, under `outline` they are untouched |
| `fill-filtered` | `fill <box> <block> keep`, or `replace <filter>` | each cell may hold the block or what it held; where the filter is one bare block id and the account (§4.2) holds exactly one block for the cell at the write's date, the cell is written or kept by comparing ids |
| `clone` | `clone <box> <pos>`, bare or with `replace`, `masked`, `filtered <filter>`, `normal`, `force`, `move`, `strict`, in one dimension | each cell of the destination — the box of the source's size whose low corner is the named point — holds what the account holds for the matching source cell at the write's date; under `masked` or `filtered` it may hold that or what it held; under `move` each source cell holds air |

- What a written block leaves for a walker is read off the block, by the one function the engine's own writes use (`RegionWrite::of_block`): a collider is a wall and a floor, a fluid floods, a block a body passes through opens, air clears.
- **The box of a `fill` and of a `clone` is what the names say**, so its volume is known at build. A `fill` or a `clone` whose box holds more cells than one command may write is `DW1176`, naming the count and the limit **[unsupported: that the game refuses the whole command past `max_block_modifications`, which a delve leaves at 32,768 (`emit::functions`); U3]**.
- **A write lands in a loaded chunk.** The engine adds the columns of every read and bounded write to the span it holds loaded for the session, through the one function that span is written by (`commands::forceload_add_lines`) **[read: `emit::functions` holds every piece, claim and batch loaded for the same reason; that an unloaded chunk fails the command is U3]**.

### 4.2 An authored write is one more source of the account that exists **[authored]**

`plan::effect_writes` is the one reading of "this effect lays that block in that box". It reads five spellings today — a gate, a region, one block, a way, and, through `edit_events`, a `by-effect` batch. The `run` effect is the sixth: it yields the read Space writes of every function it reaches, each with its own certainty. Everything downstream is unchanged and reaches authored writes by construction:

- **The dated region model** (`dated_writes`, `RegionEvents`): a certain write under a forced root is a forced event at that step; every other is the unforced event the model already has — a fill assumed to stand from the first step and never credited as footing, an opening never credited.
- **What a cell may hold** (`Write`, `runtime_writes`, `possible`): every block an authored write may lay, in every cell it may lay it, beside every block the engine's own writes may. This account lives in `compiler::sculk` and is read by the signal rule, the sculk proofs and the light fixtures; it moves, unchanged, to a module of its own, `compiler::mayhold`, since it belongs to the cell and not to one family of blocks.
- **The validation worlds**: the world written for a story state holds every read write dated at or before it, as it holds the engine's.
- **A trial** (spec-0149): its establishment completes each step in front of a play by the engine's own completion function, which runs the `run` that reaches an authored write, so the trial's server holds every dated write as a player's does, and lays in front of each earlier `when` step the state each of its `stays` rows leaves, by the line the condition drive writes an entry with (§7.2), so a lever the path throws is thrown on the trial's server too (corrected in round 10: the establishment laid none); its watch takes the cells a `run` in the bundle that answers the play can lay — every read write and declared frame of a function the `run` reaches — as the engine's own, as it takes the verb's (`Account::boxes_under_run`). (Added when trials landed beside this step.)

The account is per cell. Where the region model keys a write by the region a verb named, an authored write that covers a gate's or a way's cells is decomposed onto them, so that a `shut` way whose cells an authored `fill` clears is shut before the write's step and open after it.

**The model covers what ships.** spec-0146's test over the emitted tree is widened to every `space` line the build ships, emitted or authored: each read line's cells and blocks are ones `possible` returns; each bounded line is listed with its frame; each count is printed, and a planted authored `setblock` with no write behind it is red.

### 4.3 What stays refused, and why **[authored]**

Each is `DW1149`, naming the form that would be read and the story's own surface where one exists.

- `destroy`, on `setblock` and `fill`: it drops the blocks it removes as items a member can pick up, a write of Holdings whose stacks are the game's own loot **[unsupported: U3]**.
- A block state carrying data (`minecraft:chest{Items:[…]}`), `data` and `execute store` on a block, `item` and `loot` into a block: a block entity's data is whatever the block holds — stacks, a sign's text, a spawner's bodies, a command — and the reading that tells them apart is not built. `DW0731` refuses a command block, a structure block and an embedded `Command` in an authored write as it does in a piece.
- `clone` whose source may hold a block that carries a block entity (`block-entities-1.21.11.tsv`): the copy carries its data **[unsupported: U3]**.
- `clone` across dimensions, `place` in all four forms, `fillbiome`: a delve plays in one dimension; `place` draws from registries a campaign's `content/` does not hold and three of its forms from the world generator **[read: the `registry` properties of `place`'s arguments in `commands-1.21.11.json`]**; a biome is the engine's (`set-atmosphere`). A piece stamped at run time is a `by-effect` batch.
- A write whose cells hold something the engine itself placed and keeps — a trap's hardware and dispenser, a press block, a holder, a rest object, a timed gate — is a write to the engine's own state, `DW1150`, at the build. The cells are the ones the edit replay keeps a batch off (`compiler::edit`), by one enumeration both read.

## 5. Frames

### 5.1 Frames the engine derives **[authored]**

- **Of an uncertain write**: the cells it would write, with the blocks it would lay. This is the unforced event of §4.2.
- **Of a block that acts by itself**: the cells the behaviour table says it can come to occupy (§6.2), for every cell that may hold it, as placed or as written.
- **Of a body**: the cells its class can take it to from where it is put (§8.4).
- **Of an item a member places from**: for each item of `item-use-places-block-1.21.11.json` that any stack of the campaign can put in a member's hands at any step — a kit, a loot table, a `give-item`, a `hand`, a play's `yields` — the cell above every cell that may hold the fluid the item is placed on may hold the item's block, from world load on, wherever the party is **[unsupported: the cells `PlaceOnWaterBlockItem` places into, and on which fluid states; U4]**. Nothing narrows it by reach or supply date: the worst is that it is there to a proof that needs closure, and it is never footing to one that needs passage.

### 5.2 A frame the author declares **[authored, under ADR-0041 §4.3]**

Where a function writes at a target computed at run time, its author says how far that goes, in one object of the stage-5 document beside `conditions[]`:

```
frames[] { function: "<path>", within: [ <place>, … ], lays?: [ "<block>", … ], note? }
```

- `function` is the path of a file under `content/function/`, as `run` names one; a path nothing holds is `DW1148`. One entry per function; a second is `DW1172`.
- `within` is one or more places, each a `PlaceRef` as a pulse's is; an empty list is `DW1172`.
- `lays` is the blocks the function's computed writes may lay, each a block of the pinned registry (`DW1172` otherwise). It is taken together with every literal block of those lines, so it is needed only where a line's block is itself not literal; such a line with no `lays` is `DW1149`.
- The frame covers the function's own Space clauses in a read form whose target is computed or whose block is not literal, and no other: a clause that can be read is read, and a function it calls has its own frame. A frame on a function with no such clause is `DW1173`: a declared thing that binds nothing. A `clone` whose source is computed stays `DW1149` inside a frame: what it copies is whatever stands there, a block carrying a block entity's data among it, and a frame bounds where blocks land, not what a copy carries.
- The places resolve at the build through the one resolution a `PlaceRef` takes (`Plan::zone_box`, `horizon::place_bounds`); a place naming neither or both of `region` and `place` is `DW0929`, an anchor no piece provides `DW0142`, an unknown place `DW0112`, as for a pulse.
- A frame is a region of the world, not a field of one fact: every write of the function whose place is computed lands inside `within` — a block laid or cleared (Space) and a body made (Bodies, a striking body of Harm among them, §8.4, §10). Only Space needs more than the region, the blocks of `lays`; Holdings has no place to bound. So no fact takes a key of its own, and a second fact never takes a second field. (Corrected from a `space` key: the region was the same for every fact, and a key per fact would have repeated it.)
- `note` is the author's own, read by nothing.

### 5.3 The worst case, on both sides **[authored]**

Inside a frame, and for a write taken to fire or not, each proof reads the reading that is worse for its own claim. spec-0145 §7 states this for a consumer under a condition no proof leans on and built it into the three views of a gate; a bounded write is read the same way, through the same views, and adds no reading of its own.

| Fact | To a proof that needs passage, footing, presence or possession | To a proof that needs closure, concealment, absence or safety |
|---|---|---|
| Space | every cell of the frame is impassable and no floor; a block the story acts on there may be gone | every cell of the frame may be open, and may hold any block the frame lays: the shut model takes the way as open — a gate shut in some configuration whose cells lie in a frame is `DW1011`, since a write inside it may clear the gate — and the signal rule takes every block as laid |
| Bodies | a body the write brings or moves is not where the story needs it | the body is there: it may block a way it can stand in, press a block a body sets, and harm what its class harms |
| Holdings | a stack the write hands is not held | the stack is held |
| Harm | — | the harm is live wherever it can land |

A frame always states its blocks, by a line's literal or by `lays`, so the signal rule and the behaviour table judge a frame as they judge a write. A way a proof would need through a frame is refused by the code that names the claim, and the message names the frame, the function and the line.

## 6. The behaviour table

### 6.1 What it holds **[the measure authored; the rows read by the dumper]**

`crates/dsl/data/block-behaviour-1.21.11.tsv` holds one row per block of the pinned registry and one column, `set_by` (spec-0146 §6). This step adds three, written by `tools/maintenance/dump-block-behaviour.py` from the pinned jar. Each column has a mechanical measure that finds every block the column could concern, and a declared reading list in the dumper — a class, a method and what was read there — that classes each one found; the dumper refuses to write the table while a block the measure found has no entry, so a pin that adds one cannot regenerate the table until it is read. `--check` diffs the regenerated table against the committed one.

| Column | What a row says | The measure that finds the blocks | The reading that classes them |
|---|---|---|---|
| `sets` | for each input of `set_by` (spec-0146's four, and `burst`, a wind charge's burst, §7.3): the property it sets, the values it can set it to, how the value holds — `stays` until an input sets it again, `while` the input lasts, or `lapses` by itself after a stated number of ticks — and, for a `touch`, the bodies it counts (`entity`, `living`, or `arrow`: a wooden button's `touch` is an arrow lying in it, never a member's body); `none` where the hook runs and sets nothing (an iron door's `use`) | every block whose `set_by` is not empty **[read: 225 of 1,166 at this revision, the table's own header]** | the hook `set_by` found, read for the property and the values written; `unread` where no entry is made |
| `self` | what the block does with no signal and no input, any of: `flows` (a fluid; `flows[waterlogged=true]` where only those states carry one); `falls` (into a cell a falling block is free to enter); `breaks` (it goes when what it stands on or hangs from goes); `turns`, with the blocks it can become and the box, in cells, it can come to occupy; or `rests`, none of them | a state that carries a fluid; a class assignable to the game's falling interface; a state the support table gives a support or leaves unjudged; a state the game ticks at random; a class that schedules a tick for itself when placed | `flows`, `falls` and `breaks` are the measure's own answer; each tick that runs is read per class that declares it; `unread` where no entry is made |
| `kept` | whether a block that reads a signal keeps a state a command or a piece gave it with no signal to hold it: `keeps`, `keeps[<property>=<value>]` (a state whose property holds the value is kept, any other may revert: a door laid with `powered=true` closes at its next neighbour update), or `reverts` | every block the redstone table marks a reader **[read: 114, `redstone-1.21.11.tsv`]** | the method that compares the signal with the state; `unread` where no entry is made |

**An unread row takes the most adverse reading, and is never a reason to refuse a block.** An `unread` input sets nothing a proof may lean on and may set anything (§7.3). A block `unread` in `kept` may hold any state of its id, read as each one property at each other value. A block `unread` in `self` is counted and printed with the cells that hold it, and is not entered: read as `turns` into any block, it makes every grass floor no floor and every leaf beside a door an origin, so it waits for its row to be read.

Tests hold the table: its row count equals the pinned block registry's; every block the three measures find has a class or `unread`, the counts printed per column; and two agreements with records made by another method — every fluid `blockshape::collision_class` knows flows in every state, and no other id does (a waterloggable block flows in its `waterlogged=true` states); every block `docs/reference/doors-by-hand.md` records as opened by hand has `use` setting `open` to both values with `stays`, and the iron door and iron trapdoor have no input. **[read: round 1; the record is `docs/reference/authored-content.md`.]**

The names the measures start from are the game's mapped names, confirmed in the pinned jar: `net.minecraft.world.level.block.Fallable`, `BlockBehaviour.isRandomlyTicking` (asked per state), `BlockBehaviour.onPlace` reaching `ScheduledTickAccess.scheduleTick`, and the `neighborChanged` of each reader **[read: U1, `docs/reference/authored-content.md`]**.

**The rows this step enters as read**, because its own surfaces rest on them: in `sets`, the lever, the buttons, the pressure plates, the target, and the doors, trapdoors and fence gates a hand opens; in `kept`, the doors, the trapdoors and the fence gates; in `self`, every row the three mechanical measures answer. Every other row may stand `unread`, and the dumper's refusal applies to it from the pin after this one.

### 6.2 What a block does by itself, as a frame **[authored]**

Three things follow a write with no command between, and each is a closure over the account of what a cell may hold, computed where `possible` is, for the engine's writes and authored ones alike. None models the game's timing or distances.

- **A fluid flows.** Every cell the engine's one flow model (`assembled::flood`, the model the placed world is flooded by: down without limit, to the four sides to the game's decay range, pooling) reaches from a cell that may hold a fluid, through cells that may hold a block that does not dam it (`assembled::flood_role`), may hold that fluid. A second flow model with no decay would be a second implementation of one question, and refuses every floor a waterlogged block stands on. A cell that may hold a fluid is impassable and no floor, as a flooded cell is today. This closes the gap `RegionWrite::Flood` records, that a written fluid's spread and a cleared wall beside water are not modelled.
- **A block falls.** For a cell that may hold a `falls` block over a cell a falling block may enter (`support-bases`, flag `f`), each cell below it down to the first it cannot enter may hold the block, and the cell itself may be empty. The settling is the one a `collapse` already computes (`nav::CollapseGeometry`).
- **A block breaks.** A cell holding a `breaks` block whose every support (`support-1.21.11.tsv`) may be gone may be empty.

A frame the engine derives is undated: to a proof that needs passage it stands unforced from world load on, so a forced fluid write's spread walls its cells before the write's step. A block that `turns` may hold, in the cells its row states, any block its row lists. A world rule the engine sets keeps a behaviour from happening at all — fire does not spread, a mob changes no block, TNT does not explode (`emit::world::sealing_commands`) — and a row whose behaviour such a rule stops says so and is read as `rests`.

A cell that may hold a reader whose `kept` is not `keeps` may hold any state of that block. This answers the question spec-0146 §12 left to this step, for a piece's blocks and a write's alike: a door laid open by a command stays open and is read as written; a lamp laid lit may be lit or not.

## 7. The entry as a readable atom

### 7.1 The reading **[authored; the row is §14's debt]**

The atom table (`condition-atoms-1.21.11.tsv`) gains one row, `block pos block`, with the reading `entry`. A clause takes it in one form: `if block {{pos:<anchor>}} <id>[<property>=<value>]` or the same under `unless`, the position one name, the block one bare id with exactly one property and no tag and no data. The clause asks that the property have one value; `unless` asks for the other where the property has two, and is opaque where it has more.

The clause is an `entry` atom when, at the build:

- the named cell holds a block of that id as assembled, and nothing in the account of §4.2 may write that cell, by the engine or by content, read or bounded;
- the block's `sets` row holds an input that sets that property to the value asked, or the value asked is the one the cell is assembled with and some input sets it back.

In any other case the clause is opaque, and the ledger says which of the two failed. The clause's form and the table's half are read where the condition is read, with no world; the cell's half is judged at the build, against the world as assembled and the account (`compiler::entry`). A condition whose entry atoms pass the first half stands derived until then; a `when` step the path performs over one whose cell fails is `DW1157`, naming the clause and which condition failed, and the ledger counts the clause opaque.

### 7.2 How it is attained **[authored; the game's behaviour read where marked]**

The table says a player's input sets that state, so the engine derives the attainment with no play and no premise (ADR-0041 §4.5):

- **`use`**: the block is pressed by a member's hand. The proof is the one a press trigger's block already has — a standing cell the party reaches from which the click lands on the block (`compiler::pressable`, `clickbox`, `eclipse`). **[read: `docs/reference/doors-by-hand.md` — a use by an adventure-mode player reaches the block's own hook; `compiler::pressable` — a lever's and a button's press is the block's own.]**
- **`touch`**: a member's body occupies the cell. The proof is the one a `place` atom has (spec-0145 §5.2), over the cell.
- **`shot`**: the block is hit by a member's projectile. The proof is the one a `shot` trigger has (`nav/shot.rs`), with a ranged item in supply.
- Each attainment is refused by the code its proof already has: a `use` with no stance is `DW0426`; a `shot` with no bow and arrows by the step is `DW1090`, and with no arc `DW1091`; a `touch` cell nobody stands in is `DW0850`. A `use` or a `shot` is made from a stance in the walk region from where the party begins (as a `shot` trigger's is), fixed once per plan beside the step's own.
- **`strike`**: never attained. **[read: `docs/reference/authored-content.md`, *a blow on a block*: `ServerPlayerGameMode.handleBlockBreakAction` returns on `Player.blockActionRestricted` before it calls `BlockState.attack`, the hook the `strike` input names]** In a delve no member's blow reaches the block, since no stack carries `can_break` (§3.2), and no body but a player's makes the input. An atom whose only input that sets the value asked is `strike` is opaque, and the ledger says so.

How the value holds decides what one condition may ask together. A `stays` value is set by an act and stands, so any number of them are performed one after another, in the world as it is at the step. A `while` value holds only with the body there, and a `lapses` value only for its ticks, so a condition's **momentary** atoms — its `place` atoms, its `while` entries and at most one `lapses` entry — must be satisfiable by one body at one standing cell: the place boxes and each `while` entry's cell share a cell a member's body occupies, and the `lapses` entry is pressed from it. A condition that asks more of one body is derived and unattainable, and an objective that waits on it is refused by the code that already refuses a box nobody can stand in (`DW0850`).

**Where it stands** follows spec-0145 §5 with nothing added. A `when` objective over a derived condition with entry atoms is proven at its step, and the exported path's `when` step carries, in order, each block to set — its cell, the input, the value — then the cell to stand in; the path's format moves to 22 and the harness refuses a step it does not know. A `when` trigger over one is an act the party performs. A gate does not lean on an entry atom, for the reason it does not lean on a place.

**How it is dispatched.** From the state, by the condition tick of spec-0145 §3, which tests the clause every tick. A generated PackTest brings an entry atom about by writing the state the input leaves, `setblock <cell> <id>[<property>=<value>] strict`, in the one function every template drives a condition through (`condition_drive`): no command presses a block. One dispatch serves every reading; a `lapses` value holds for more ticks than the tick's period **[unsupported: the hold of each button, entered with its row; U1]**.

### 7.3 Its worst case **[authored]**

To a proof that needs the condition not to hold, an entry atom may hold wherever the input can be made in that state of the story: a `use` or a `shot` wherever the party can reach the act; a `touch` wherever the party can stand in the cell **or any other body can come to be** — the answer `compiler::sculk::free_body_reach` already gives for where a body the party does not steer may be, with the bodies content makes among them (§8.4). A `strike` sets nothing in a delve (§7.2), so it is no input here. A block whose `sets` row is `unread` for any other input in its `set_by` may be in any state, so no atom over it is an `entry`.

What an entity a use launches does where it lands is read (**[read: U9, `docs/reference/authored-content.md`, *what a launched entity does where it lands*]**): it reaches a block's `onProjectileHit` (the `shot` input), its `entityInside` while it lies in the block (a `touch` the row counts by `arrow`), and, for a wind charge, `onExplosionHit` under a burst that triggers blocks — the lever, the buttons, and the doors, trapdoors and fence gates a hand opens set their own state there. The table measures the last as a fifth input, `burst`, read like the others. A burst is never an act the path performs, and to a proof that needs the condition not to hold it may be made wherever a wind charge can land; a block whose `burst` row is `unread` is held as any block an input sets unread is: no atom over it is an entry. (Corrected from holding every block such a hook sets as `unread`: the reading shows the lever is one, and the lever is the atom's first case.)

## 8. Bodies

### 8.1 The body table **[the measure authored; the rows read by the dumper]**

`crates/delvec/data/body-classes-1.21.11.tsv`, one row per entity type of the pinned registry **[read: 157, the count `entity-bodies-1.21.11.json` holds, the types `EntityType.<clinit>` registers and the running registry's]**, written by `tools/maintenance/dump-body-classes.py` with the same split as §6.1: a mechanical measure, a declared reading list, a refusal to write while a type the measure flags has no entry. Sizes stay where they are (`entity-bodies-1.21.11.json`); this table holds what a body does.

| Column | Values | The mechanical measure | Unread |
|---|---|---|---|
| `solid` | `no`, `yes`: another body cannot pass through it and can stand on it | a class of the type overrides the game's test of whether it can be collided with | `yes` |
| `moves` | `still`, `falls`, `self` | assignable to the game's mob class or its projectile class is `self`; every other type is read | `self` |
| `harms` | `no`; `fights` (a mob that attacks); `strikes` (it hurts what it meets or where it lands: a projectile, a primed explosive, a bolt, a cloud, a falling block) | assignable to the game's enemy interface, or holding an attack-damage attribute by default, is `fights`; assignable to the projectile class is `strikes`; every other type is read | `strikes` |
| `changes_blocks` | `no`; `ruled` (only under a world rule the engine holds off); `yes`, with the blocks and the box where the row can state them (`yes:<blocks>:<box>`, the box `column` beneath where it is made or `frame+<n>`, its frame grown by n cells) | a method of the type's own classes calls a block write (`LevelWriter.setBlock`, `removeBlock`, `destroyBlock`, `Level.setBlockAndUpdate`, `Level.explode`) or a block class's method that makes one (`DoorBlock.setOpen`); the own classes are the type's class and its ancestors below `Entity`, the classes nested in them, and every class under `net.minecraft.world.entity` they construct or call statically, but no other type's; a read entry names every write site it accounts for, and a site it does not refuses it | `yes`, with no box |
| `runs_commands` | `no`, `yes` | a method of the type's own classes calls `BaseCommandBlock` or `BaseSpawner`: the two minecart types that carry a command block and a spawner | `yes` |

The names the measures start from are the game's mapped names, confirmed in the pinned jar: `Entity.canBeCollidedWith(Entity)`, `net.minecraft.world.entity.Mob`, `net.minecraft.world.entity.projectile.Projectile`, `net.minecraft.world.entity.monster.Enemy`, `DefaultAttributes` with `Attributes.ATTACK_DAMAGE`, `vehicle.minecart.MinecartCommandBlock` and `MinecartSpawner`; a type's class is its registration's factory in `EntityType.<clinit>`, and `ServerPlayer` for the player, which no factory makes **[read: U2, `docs/reference/authored-content.md`]**.

Tests hold it: the row count equals the pinned entity registry's; every type `peaceful-despawn-1.21.11.json` lists is `fights` or `strikes`; every type whose category in `entity-engagement-1.21.11.json` is `monster` is `fights` or `strikes`, or is one the game keeps on peaceful whose `harms` a reading answers `no` — a loosening, in those words: `zombie_horse` is `monster` and attacks nothing (`ZombieHorse.addBehaviourGoals` adds `FloatGoal` and `TemptGoal` alone), so the agreement as first written was false of the game; every type a `summon` in the gallery primary's shipped functions makes — its waves, NPCs and props — has a row with no column unread. A type whose `runs_commands` is `yes` is refused in an authored `summon` by `DW0731`.

### 8.2 Whom a selector reaches **[authored, under ADR-0041 §4.10 item 6]**

Judged from the selector's parsed arguments, never its text.

- **The party**: every selector reaches a member unless it excludes players by type — `type=!minecraft:player`, or a positive `type=` of another type — or is a `{{body:…}}` name.
- **A body the engine owns**: `{{body:<id>}}` reaches exactly the bodies the name stands for — one for an NPC or an actor, every body of a wave for a wave. `@a`, `@p` and `@r` reach none. Any other selector reaches one unless it carries a positive `tag=` of a **born** tag.
- **A born tag** is one the content puts only on bodies it made and on players: it appears in the `Tags` of a read `summon`, and every `tag … add` of it in the campaign's functions selects players only or carries a born tag itself. The set is the greatest such set, computed over every function once. A tag any line adds through a selector that may reach an engine body is not born.
- **A body the content made** is one a read `summon` gave a born tag.

A write whose selector may reach a body the engine owns, otherwise than by its name, is `DW1150`: the engine's bodies are its own state (ADR-0041 §4.3).

**What a `{{body:…}}` name expands to.** **[read: `authored::names::expand`, `emit::effect::body_name_selector`, `commands::single_entity_violation` at `512b9104`]** The name expands to the selector the engine's own lines address the body by — `@e[tag=<the body's tag>]`, with `type=!minecraft:interaction` for an NPC — and carries no `limit`, so an argument the pinned tree declares single-entity (`amount: single`: `data … entity`, `ride … mount`, a `teleport` destination, `damage … by`, among others) refuses it at the walk as an invalid line (`DW1147`). Settled so, by round 6: a name that stands for one body — an NPC's or an actor's — expands to that selector with `limit=1` added, so it parses wherever the tree takes one entity and still reaches exactly the body; a wave's name stands for many bodies, expands with no `limit`, and a single-entity argument refuses it as it does today. The engine's own lines are not changed: the `limit` is added by the expansion of the name and by nothing the emitter writes. The selector reading of this section reads the expanded name as the name, with or without the `limit`. A single-entity argument over many bodies is written as the engine writes it, `execute as <selector> run … @s …`, which §2.2 reads through the line's own `execute as`.

### 8.3 The forms that are read **[authored]**

| Form | The clause | What it writes |
|---|---|---|
| `make` | `summon <type> <pos> [<data>]`, the position named or offset, the data literal | a body of that type at that place, of the class its row gives, narrowed by the keys below |
| `put-body` | `teleport` or `tp` of one NPC's or actor's `{{body:…}}` to a named or offset position | that body stands there from the write's date, in the one account of where an engine body stands that `move-npc`'s arrival writes, with no walked leg |
| `put-party` | `teleport` or `tp` of `@a`, with no argument, to a named or offset position | not entered (round 6, §11's rule): the `teleport` effect seats each member on a cell of their own and keeps a member watching a cutscene under the camera, the proofs rest on both, and the line has neither; `DW1149` |
| `strike-here` | `summon minecraft:lightning_bolt <pos>` with no data | the model's own reading of the `lightning` effect at that mark |
| `change-own` | `teleport`, `tp`, `kill`, `damage`, `effect`, `attribute`, `ride`, `rotate`, `data merge`, `data modify`, `data remove`, `item` — on a selector that reaches only bodies the content made | the content's bodies are its own (§8.4) |
| `affect-party` | `effect give` to a selector that reaches only players, the effect and its numbers literal | the model's own reading of the `give-effect` effect |
| `turn-party` | `rotate` of a selector that reaches only players | nothing a proof reads **[read: the row's handler calls `Entity.forceSetRotation`, `docs/reference/authored-content.md`]** |

- **The data of a `make`** is read for five top-level keys and no deeper: `Tags` (the tags it is born with), `NoAI` (a `self` mover that is a mob is read as `falls`), `NoGravity` (a `falls` body is read as `still`), `Passengers` (each is a `make` at the same place), and a falling block's `BlockState` (the block it lays, a Space frame over the column beneath it by §6.2) **[read: U7, `docs/reference/authored-content.md`; the narrowings of `NoAI` and `NoGravity` are not applied by round 6, which reads each body at its row's own, more adverse, `moves`]**. A falling block carrying block-entity data is `DW0731`'s.
- A `put-body` of a body whose position the engine keeps as its own state — a fixture, in `compiler::affordance`'s class — is `DW1150`. Its destination is a posted place, read by `DW0511` and `DW0896` as any post is.
- **A member moved alone** — `teleport` of `@s`, of `@p` or of a filtered `@a` — is not read and is `DW1149`: where the party can be is what every reach proof is made of, and one member elsewhere is a state the model does not hold. So are `effect clear` on a player (the engine grants effects of its own), `attribute`, `ride`, `spectate` and `spreadplayers` on a player, and every write of an engine body but `put-body`.

### 8.4 A body the content made, in the model **[authored]**

Such a body is never something a claim needs: no objective names it and no census counts it (spec-0145 §4.4). It is read only for what it can spoil, by its row.

- **Where it may be** is its frame: for `still`, the cell it is put in; for `falls`, the column beneath that; for `self`, every cell the nav model's own walk of a free body reaches from there (`World::mob_moves`), and everywhere for a type the model does not walk. A body made at a computed position is bounded by its function's frame: it may be made in any cell of it, and is read from every one (round 8); with no frame it is `DW1149`.
- **Its row holds while the content leaves it alone.** A born tag whose bodies some line writes by any `change-own` clause but `kill` and a named or offset `teleport` loses every narrowing: those bodies take their type's own row and may be anywhere.
- **`solid: yes`**: its frame is read as a Space frame laying a full collider (§5.3) — a way may be blocked, and a step may be offered.
- **`harms: fights`**: an aggro source at the place it is put, read by `DW0478` beside a wave's seats (`nav::aggro_sources`). Whether the fight is fair is the designer's.
- **`harms: strikes`**: a write of Harm, held to §10.
- **`changes_blocks: yes`**: a Space frame of the row's blocks over the row's box around its frame; a row with no box bounds nothing and the `summon` is `DW1149`, naming the row. `ruled` is read as `no`.
- **A body that is not `still`** joins the bodies `free_body_reach` answers for, so that a plate it could stand on is one somebody may press (§7.3).

## 9. Holdings **[authored]**

| Form | The clause | What it writes |
|---|---|---|
| `hand` | `give <players> <stack> [<count>]`, the stack and count literal, the selector reaching only players | the model's own reading of a `give-item` effect of that stack |
| `take` | `clear <players> <item> [<count>]`, the item one bare id | the party no longer certainly holds that item |

- **The stack of a `hand`** is held to the rules of a stack's `components` (spec-0144 §7), by the same function: its id is the pinned registry's or the campaign's; each component key is of class `none`; a `custom_data` key under the engine's prefix is `DW1150`. A key whose fact a typed field of the stack owns — an enchantment, a potion, a rocket's stars, a name — has no typed field to go to in a command and is `DW1149` here, with `give-item` named as the surface that carries it.
- **A `hand` is certain** only when it is a certain line under a forced root and addresses `@a` with no argument, or `@s` where the executor is a member. Any other is the same effect under a term no proof leans on: the stack is possibly held (§5.3).
- **A `take` is read by footprint.** It is admitted when no stack the story hands, asks for or reads names that item — the items of every stack `for_each_stack` enumerates, of every objective, gate and `holding` atom — so that content takes back only what content gave. A `take` of an item the story names, a `clear` with no item, and a `clear` by tag or by component are `DW1149`.
- `item` on a player, `loot`, `enchant`, `recipe` and `experience` are not read.

## 10. Harm **[authored, under ADR-0041 §4.8]**

A player is harmed by content only inside a place the campaign declared dangerous, so that what shows the danger and how it is avoided are judged by the proofs that already judge them.

**The declared hazard is the lethal volume.** `lethal_volumes[]` gains one field, `dealt_by`: `engine` (the default, and today's meaning: the engine kills whatever enters) or `content`. A volume the content deals is, to every proof, the lethal volume it is today — its cells are kept out of every route (`DW0510`), no posted place lies in it (`DW0511`), what shows it is judged per caught cell in every state a body can meet it in (`DW0891`), and its `when` gates it — and the engine emits no kill for it. What it emits instead is the membership: every tick, after the condition tick its gate may read and before any function the story runs in that tick, each member inside the volume while its gate holds carries the volume's tag, and no other member does. The selector is the one the engine's own kill catches a member by, held by an agreement test over every volume the gallery declares.

**One name hands the caught.** The name kind `caught`, with the id `lethal/<id>` of a volume the content deals, expands to a whole selector for the members that volume has caught. `delvec names` prints one row per such volume. `caught` of a volume the engine deals, and of an id that names none, is `DW1146`.

| Form | The clause | Admitted when |
|---|---|---|
| `hurt` | `execute as {{caught:<id>}} run damage @s <amount> [<type>]`, with or without `at` or `by` | the target is `@s` and the line's own `execute as` names one `{{caught:…}}` and nothing else (§2.2); the amount is literal; the type, where written, is one of the damage types the `damage` effect offers (`DamageKind`) |
| `strike` | a `make` of a type whose `harms` is `strikes` | its position is named or offset, and its cell lies inside a volume the content deals |

- **The shape is the engine's own.** `damage`'s target is single-entity in the pinned tree, so `damage {{caught:…}} 4` refuses at the walk (`DW1147`) whenever the name may stand for more than one member; the engine aims its own `damage` effect at many bodies as `execute as <who> run damage @s …` (`emit::effect`), and so does content **[read: `commands-1.21.11.json`, `damage target` declares `amount: single`; `commands::single_entity_violation`]**.
- Anything else that can harm a player is `DW1174`: a `damage` whose target may reach a member and is not `@s` under the line's own `execute as {{caught:…}}`; a damage type outside the offered set, which may pass a held totem; an amount that is not literal; a `strikes` body made outside a volume the content deals, or at a computed position.
- `kill` of a selector that may reach a member is `DW1149`: it passes a held totem, which no declared hazard in a delve does **[read: `crates/dsl/src/lethal.rs`, the record of `DamageKind`]**.
- A volume the content deals in which no line hurts and no striking body is made is `DW1175`: a declared thing that does nothing.
- A hazard is read at its worst: its gate through `to_abstain`, so a volume gated on a condition no proof leans on is live in every state.
- A value one tick old: a member who left the volume within the tick is still caught for that tick, as a condition is read (spec-0145 §3).

Harm that is not a killing volume — a blow at a beat, a field that wears the party down — is the story's own `damage` effect, fired from whatever trigger the script's condition drives, and judged by `DW0473` and `DW0938` as it is today. Nothing is lost by sending it there.

## 11. How each claim is proven again **[authored]**

Every proof below is the one that exists. What is new is only what reaches it.

| Claim | Proven on the changed world by | Through | New in this step |
|---|---|---|---|
| Reachable | the reach graph and the route proofs (`DW0311` and its family, `DW0306`, `DW0546`, `DW0548`) | the dated region events of each path, exported and branch | authored events and frames in the events; the fluid, fall and break closures |
| Shut | `nav::shutmodel` (`DW1011`, `DW1063`) and the signal rule (`DW1047`) | the configurations of the region model; what a cell may hold | bounded openings and frames read as open; authored blocks and frames judged as laid; a solid body's frame |
| Returnable | the no-stranding and checkpoint proofs (`DW0315`, `DW0316`, `DW0921`, `DW1066`, `DW0322`) | the same events | nothing but the events |
| Completable | `compiler::analyze` over `compiler::flow`, each story world under its bound (`DW0927`) | each path's own events and effects | the effects an authored write is read as; the entry atom's attainment |
| Performable, Present | `compiler::presence`, `cohabit`, `clickbox`, `eclipse` (`DW1026`, `DW0896`, `DW0359`) | where an engine body stands at each step | `put-body`; a block the story acts on inside a frame is not leaned on |
| Attainable | the flow analysis and the supply (`DW0203`, `DW0204`, `DW0879`) | the effects of each bundle | `hand` and `take`; the entry atom |
| Told, Concealed | `compiler::clue`, `nav/learned.rs` (`DW1137`, `DW1053`, `DW1054`, `DW1060`) | the shut model's configurations; the campaign's strings | a way inside a frame is taken as open; text in a function stays unread, as spec-0144 §13 states |
| Protected | the twelve protection codes | the lethal volumes, the aggro sources, the effects of each bundle | volumes the content deals; a `fights` body as a source; `affect-party` and `strike-here` read as their effects |

**One traversal carries it.** Space enters at `effect_writes`. For the other three facts, the one traversal of effects every proof walks (`for_each_effect_root`) yields, at each `run`, the story effects its function's read clauses are read as — `put-party`, `strike-here`, `affect-party`, `hand` — in line order, each certain or under a term no proof leans on. Emission does not walk that expansion: the authored line is what ships.

**A reading is entered only where it is the effect.** For each such form the round that enters it compares the line the story's own verb emits with the authored clause, argument for argument, and lists every other line the verb emits; a form whose verb emits a line the authored clause lacks and a proof rests on is not entered, and is reported. An agreement test then holds each entered form: a generated pair of campaigns, one with the verb and one with the authored line under a `run` at the same place, gives the same verdict from every proof and the same rows in every ledger but the content's own.

**A proof that reads only the world as built** reads it so for the engine's own run-time writes too. The round that enters Space lists, for every proof that reads Space, whether it reads the dated account or the built world; each of the second kind whose claim a run-time write could falsify is a row of the findings ledger, against that proof and not against this step.

## 12. The codes

New, each asserted by a test and by a probe (§13):

| Code | Tier | Refuses | Quantifier | Kind (ADR-0041 §4.8) |
|---|---|---|---|---|
| `DW1171` | validation | a write whose target is a coordinate written as numbers | every write clause of the four facts, in every authored function | validity |
| `DW1172` | validation | a frame declared wrongly: a second frame for one function, an empty `within`, a `lays` entry that is no block | every `frames[]` entry | validity |
| `DW1173` | validation | a frame that covers no clause: its function holds no Space clause in a read form with a computed target or a block that is not literal | every `frames[]` entry | claim (declared and inert) |
| `DW1174` | validation; build for the arm that asks whether a named place lies inside a volume | harm written by content that can reach a member outside a hazard the campaign declared (§10) | every `damage` clause and every `make` of a striking type, in every authored function | protection |
| `DW1175` | validation | a lethal volume the content deals in which nothing harms | every `lethal_volumes[]` entry with `dealt_by: content` | claim (declared and inert) |
| `DW1176` | build | a `fill` or a `clone` whose box holds more cells than one command may write | every read or bounded `fill` and `clone` | validity |

Widened or narrowed, each keeping its number and its kind:

| Code | Change |
|---|---|
| `DW1149` (claim) | narrowed to a write that is neither read nor bounded: a loosening, in those words (§15). It gains a build arm for what needs the world: a `clone` whose source may hold a block entity, a body whose row bounds nothing |
| `DW1150` (the engine's own output) | a write whose selector may reach an engine body otherwise than by name; any write of an engine body but `put-body`; `put-body` of a fixture; a write over cells the engine placed and keeps |
| `DW0731` (danger) | an authored write that lays a command block or a structure block, carries an embedded `Command`, or makes a body that runs commands |
| `DW1146`, `DW1148` (validity) | the name kind `caught`; a frame's `function` naming nothing |
| `DW1047` (validity) | every block an authored write or a frame may lay, in every cell, through the one account |
| `DW0311` and its family, `DW0306`, `DW0546`, `DW0548`, `DW1011`, `DW1063` (story completability; a shut way got round) | authored events and frames; the message names the function and the line, and, for a way only a bounded write provides, both remedies of §3.1 |
| `DW0510`, `DW0511`, `DW0891` (story completability; protection) | volumes the content deals, by their existing quantifier |
| `DW0478` (protection) | a `fights` body the content makes |
| `DW0204`, `DW1043` (story completability; the engine's warning) | a stack an authored `hand` gives |
| `DW0943`, `DW0958` (protection) | `affect-party` and `strike-here`, read as their effects |
| `DW0850`, `DW1157` (story completability) | a condition's momentary atoms asking more than one body can do; an objective waiting on a `block` clause that is no entry |
| `DW0984` (validity) | the membership lines of volumes the content deals |

No craft code is added.

## 13. The ledger, the names, the gallery, the pages

**The binding** **[authored, under Vacuity]**. `delvec build` prints `world-write binding: W write clause(s) in N function(s) — R read (s space, b bodies, h holdings, m harm), B bounded (u uncertain, f in F declared frame(s), all unproven), X unreached; dated: c at C forced root(s); space: e event(s) entered, k cell(s) laid, L of L shipped space line(s) covered; frames derived: fl fluid, fa fall, br break, pl placed by a member cell(s); entries: a atom(s) (u use, t touch, s shot), o block clause(s) opaque; bodies made: m (st still, fa falls, se self; so solid, fi fights, sk strikes); hazards dealt by content: z; tables: forms a/b clause ends read, behaviour sets p/q, self r/t, kept v/w, bodies x/y`, zeroes included, and writes `validation/world-writes.json` with the same counts, a row per write clause — file, line, form, target, standing, the reason where it is not read, the root and step where it is dated — a row per frame, and the SHA-256 of the canonical form of each row. A campaign whose content writes nothing prints the line with zeroes.

**The names.** `delvec names` gains: a `caught` row per volume the content deals; and, on each `pos` row whose anchor's cell holds, in its piece, a block with a read `sets` row, the clauses that read it, whole and ready to copy, with the input and the hold in words (`if block {{pos:anchor/lever-a}} minecraft:lever[powered=true]` — thrown by hand, stays). It still prints no coordinate.

**The gallery** **[authored, under spec-0039]**. `delvec schema --stage all` exports `frames[]` and `dealt_by` from the types, and the stage `content` gains one enumeration, the write forms, with `caught` among its name kinds and `entry` among its readings. The primary binds:

- **the sight of ADR-0041 §8**: a vault behind a `shut` way; three levers in a piece with nothing between them and the door; a `party` condition over two thrown and one not; a `when` trigger on it running a function whose one line is a `fill` of air over the way's box; an objective beyond the vault;
- every Space form, at a forced root; one uncertain line; one function with a declared frame and a computed `setblock`; a written fluid and a written falling block, each with a non-empty derived frame; a door laid open;
- an entry atom of each input read, the `touch` one on a plate that fires nothing by itself;
- a `make` of a still body with a born tag and a `change-own` on it; a `put-body` in a function a cutscene step runs; a `put-party`; a `hand` and a `take` of the content's own token; a volume the content deals with a `hurt` line and a `strike`.

Each is accepted by perturbing it and checking the thing only it could move: for a read write, deleting the line turns the claim that rests on it red; for a bounded one, its row of `validation/world-writes.json` moves; for the vault, deleting the `fill` is `DW0311` or `DW0548` for the objective beyond. (Corrected when the gallery was built: this said laying the door open in the piece is `DW1011`. No probe can state that: a probe edits stage documents, never a piece; an at-build world-edits batch over the door's cells is overwritten at world load by the gate's own seal, so the build is green; a content line over them is the vault's own write, judged by `DW0317` when it is not certain; and a frame over them is `DW1011` for a frame, held by `content_frames.rs`. Stating it would take a variant piece whose door's region declares no block, and such a region is no shut way, so nothing is left for `DW1011` to judge.)

Refusal probes, each the primary plus one declared edit: `a-setblock-at-a-number` (`DW1171`); `two-frames-for-one-function` (`DW1172`); `a-frame-on-a-function-that-computes-nothing` (`DW1173`); `a-hit-on-everyone-everywhere` and `an-arrow-made-outside-any-hazard` (`DW1174`); `a-hazard-nothing-harms-in` (`DW1175`); `a-fill-too-large-for-one-command` (`DW1176`); `a-fill-that-drops-what-it-breaks`, `a-chest-laid-with-its-contents`, `a-member-moved-alone`, `a-clear-of-a-story-item` and `a-computed-setblock-with-no-frame` (`DW1149`); `a-kill-of-every-zombie` and `a-fill-over-a-trap` (`DW1150`); `a-command-block-laid-by-a-function` (`DW0731`); `a-bridge-laid-behind-a-score` (the code that judges a way a skippable beat opens, its message naming the line and both remedies); `a-lever-written-by-a-function` (`DW1157`: the clause is no entry, the cell being written); `two-plates-for-one-body` (`DW0850`); `a-lamp-written-beside-a-lever` (`DW1047`); `a-caught-of-a-volume-the-engine-deals` (`DW1146`).

**The pages.**

- `docs/reference/compiler.md`: the stage-5 rows `frames[]` and `dealt_by`; the pipeline's place for the reading of authored writes and for the closures; `validation/world-writes.json` and the binding line; the record of the account of what a cell may hold, with the three closures, replacing the note that a written fluid's spread is not modelled; each new code's row on the page of the module that declares it.
- `docs/reference/authored-content.md`: the creator-facing section — what a function may write, the forms, what makes a line certain, a frame, a hazard the content deals, a lever read by a condition, what is refused and the repair — and, as its record half, each row of the write-forms table and each read row of the behaviour and body tables with its read site.
- `docs/reference/tools.md` and `crates/delvec/data/PROVENANCE.md`: the body dumper, the three behaviour columns, the two new tables, each with its hash; the new rows of `delvec names`.
- `docs/reference/delvec/compiler/`: a page for `mayhold`; the `sculk`, `signal`, `condition` and `lethal` pages state what moved.
- The `/new-delve` page gains, in its content step, four mandatory moves: run `delvec names` and take every target, every `caught` and every entry clause from it; write whatever the story must rest on as a plain line, with no `execute` and no `return` before it, in a function a task's completion or a consequence runs; declare a frame for every function that writes at a computed place; declare a volume the content deals before writing a line that hurts. And one rule of thumb the agent applies by itself: a thing the story needs is written plainly and named; a thing the story can do without may be as clever as the game allows. Nothing here is a question to a person.

## 14. What is read, what is unsupported, and who owes it

Read, with the site: the structure of every clause this spec names (`commands-1.21.11.json`); the handler each row of the four facts reaches and the call that makes its class (`docs/reference/authored-content.md`, the command write table's record); the registry behind each of `place`'s arguments; the world rules a delve holds (`emit::world::sealing_commands`); that an adventure-mode player's use reaches the block's own hook, and which doors a hand opens (`docs/reference/doors-by-hand.md`); the counts of blocks set by an input and of readers (the two tables' headers); that `@a` is every player in any mode and how a volume selector admits a body (`docs/reference/authored-content.md`, the atom table's record); the curated damage types and why (`crates/dsl/src/lethal.rs`).

Unsupported, each owed by a named round of §16 before the row or rule it carries is entered as measured, with its read site in the pinned jar or a run on the pinned server recorded in `docs/reference/authored-content.md`:

- **U1** every row of `sets`, `self` and `kept` this spec enters as read (§6.1), and the hold of each `lapses` value. Paid by round 1: `docs/reference/authored-content.md`, the record of the behaviour and body tables.
- **U2** every row of the body table entered as anything but its unread value. Paid by round 1: the same record.
- **U3** what each mode of `setblock`, `fill` and `clone` writes, as §4.1 states it; that `destroy` drops items; that `clone` copies a block entity's data; that a command past `max_block_modifications`, or into an unloaded chunk, writes nothing. Owed by round 4.
- **U4** that a fluid spreads only down and to the four sides, a falling block only straight down, and a supported block only on the loss of the supports the support table names — so that the closures of §6.2 can only say more than the game does; and the cells, over which fluid states, an item of `PlaceOnWaterBlockItem` places its block into (§5.1). Owed by round 7.
- **U5** that `execute positioned <pos>` passes the chain on unchanged; that a `return` ends its function; that a failed command does not end its function. Paid by round 2: `docs/reference/authored-content.md`, the record of when an authored line runs.
- **U6** who a function runs as from each of the doors of §2.2. Paid by round 2: the same record; a `run` with no audience runs with its bundle's own source, not as nobody.
- **U7** what each of the five keys of a `summon`'s data does (§8.3). Paid by round 6: `docs/reference/authored-content.md`, the record of what a `summon`'s data does, with the comparisons of §11.
- **U8** that a `damage` with no type is `minecraft:generic`, and that a member in spectator is never caught by the selector the engine's kill uses. Paid by round 3: `docs/reference/authored-content.md`, the record of whom a volume the content deals catches; the selector catches no member the engine puts in spectator, and a spectator it did catch takes no damage of a type `DamageKind` offers.
- **U9** which hooks of a block class an entity a use launches reaches where it lands (an arrow, a trident, a wind charge's burst), and which of them set a block's own state beside `onProjectileHit` (§7.3). Paid by round 5: `docs/reference/authored-content.md`, the record of what a launched entity does where it lands; the burst is the behaviour table's `burst` input.

A reading that disagrees with this spec is entered as read and reported; a row with no read site keeps its unread value in the shipped table.

## 15. What it changes in ADR-0041, and what it does not prove

- **Corrected in ADR-0041, same branch.** §4.5 said a write whose block is not a literal is refused where a source or a reader stands within reach of its frame; a frame states its blocks (§5.2), so there is no such case, and the sentence now says so. §4.5 said an entry's condition is dispatched from the game's own report of the use where the game gives one; it is dispatched from the state, by the one condition tick (§7.2). The open question on the cost of one more proven world state said the measurement was owed before this step was specified; it is owed by this step's first round that enters a write, and the question now states what is established by reading: an authored write is one more event of the dated region model, which already bounds the distinct states a proof judges by the events a path carries (`RegionEvents::writes`), so its cost is the cost of one `fill-region` at the same root.
- **Narrower than ADR-0041 §4.3, as a debt.** `place`, and a score of the content's own set to a constant, are not read. A `clear` is read only by footprint. A block entity's data is not read. A member moved alone is not read. A `block` clause is read only as an entry, never as the result of a dated write: the story's own flag, set beside the `run`, says that.
- **A loosening, in those words.** `DW1149` no longer refuses every authored write of the four facts. What it stops refusing is read by a proof or assumed at its worst by every proof.
- **A loosening, in those words.** A declared frame is the author's word, and no check in this step holds a computed write inside it.
- **A widening that can only turn a build red.** The fluid, fall and break closures, and the `kept` reading, apply to every cell of every world, the engine's own writes and a piece's blocks included. A campaign that built before may not build after.
- **Not proven, and said so.** That an uncertain write ever fires. That a body the content made stays in the frame its class gives it once the content writes it by anything but `kill` and a named `teleport` — it is then taken to be anywhere. That a striking body's flight stays inside the volume it is made in: the trap verb proves no more of its own shot (spec-0146 §12). That a row of any table is right about the game before its debt is paid. That two members can do together what a condition's momentary atoms ask and one cannot. That a fight with a body the content made can be won, or a hazard dodged: those are the designer's.

## 16. The implementation cut

One feature branch, `feature/content-writes-the-world`; each round keeps its own branch and enters by a local merge. Rounds 1, 2 and 3 share no source file and run together. Rounds 4, 5 and 6 need all three and run together: round 2 leaves each fact's reading in a file of its own, refusing everything, so that rounds 4 and 6 each change only theirs. Rounds 7 and 8 need round 4 and run together. Round 9 needs every round before it. Round 10 is last.

1. **The tables.** `dump-block-behaviour.py` gains the three measures, the declared reading lists and the refusal of §6.1; the columns `sets`, `self` and `kept`; `dump-body-classes.py` and `body-classes-1.21.11.tsv`; the readers of each column, with the most adverse answer for an unread row and for an id no table holds; the completeness and agreement tests of §6.1 and §8.1; `PROVENANCE.md`, `tools.md` and the record half of `authored-content.md`. No surface, no change to any build. Proof: both dumpers' `--check` green; an entry removed from a reading list makes the dumper refuse, naming the block or type; the tests, with every count in the commit body. Pays U1 and U2.
2. **The reading of a line, and the account in its own module.** `write-forms-1.21.11.tsv` and its test; the pure reading of §2.1 (form, target, value); the certainty of a line, a call and a function, and the executor (§2.2); the selector reading and the born tags (§8.2); one file per fact under `compiler::authored`, each refusing every clause as today; `compiler::sculk`'s account of what a cell may hold moved to `compiler::mayhold` with every reader following. No surface. Proof: the gallery's whole build byte-identical before and after; the table test with its counts; a generated corpus — each clause end of the four facts, with each kind of target — read as §2.1 says; certainty asserted on a set of functions that covers each row of §3. Pays U5 and U6.
3. **The hazard the content deals.** `dealt_by` at `dsl_version` 0.93.0; the membership lines and their place in the tick; the name kind `caught` with its row in `delvec names`; the agreement test with the engine's own kill selector; `DW1175`; `DW1146`'s arm. Proof: a campaign with no such volume builds byte-identically apart from the version; the generated PackTest stands a body in and out of a gallery volume and reads the tag; the tick's lines counted before and after. Pays U8.
4. **Space is read.** The forms of §4.1; `run` as the sixth spelling of `effect_writes`; the dating of §3; the decomposition onto gates and ways; the loaded span; `DW1171`, `DW1176`, the Space arms of `DW1149` and `DW1150`; the widened test that the model covers what ships; the binding line and `validation/world-writes.json`; the list of §11 of which proof reads which world. Proof: for each form, the agreement test of §11 against the engine's own verb where one writes the same cells; the vault — shut before, reachable after, red with the line deleted; an uncertain bridge refused with both remedies; the one-more-state cost of ADR-0041 measured on the gallery with phase timing, before and after the vault's line, in the commit body. Pays U3.
5. **The entry atom.** The atom table's row and its form; the two conditions of §7.1 asked of the account; the three attainments and the momentary rule; the `when` step's rows at format 22 and the harness's performance of them; the worst case of §7.3, `strike` never attained (§7.2) and the hooks of U9 read; the entry rows of `delvec names`; round 5 knows that a condition its atom makes derived is one a play naming it is refused for (`DW1163`). Proof: each attainment red on its own perturbation (a lever nobody can reach, a plate in a box nobody stands in, a target with no ranged item in supply) and green on the repair; a clause over a written cell opaque; the generated PackTest throws the gallery's levers by the engine's own functions and reads the condition. Pays U9.
6. **Bodies, holdings and harm are read.** The forms of §8.3, §9 and §10; the content's bodies in the nav model (§8.4); the expansion at the one traversal and its agreement tests; the `limit=1` of a one-body `{{body:…}}` name (§8.2); `DW1174`; the body, holding and harm arms of `DW1149`, `DW1150` and `DW0731`. Proof: each form's verb-and-line comparison in the commit body, with any form not entered named; each code red and green at its line; a `fights` body beside a checkpoint is `DW0478`; a solid body in a one-wide way is the route's refusal. Pays U7.
7. **What a block does by itself.** The three closures of §6.2, the frame of an item a member places from (§5.1, §3.2), and the `kept` and `turns` readings, in `compiler::mayhold`, for every write and every cell; every campaign fixture and gallery point that turns red listed with the cell that turned it and repaired in the generator or the fixture, never by narrowing a closure. Proof: a unit test per closure, red and green; with each closure forced empty, the test that needs it passes where it must red; the gallery's derived-frame counts in the commit body. Pays U4.
8. **Declared frames.** `frames[]`; `DW1172`, `DW1173`; the two-sided reading of a frame in the region model, the shut model and the signal rule. Proof: a way through a frame refused, naming the frame; a shut way inside a frame refused by the shut model; a reader beside a frame that lays a lever is `DW1047`; a campaign with no frame byte-identical.
9. **The gallery and the pages.** The schema export, the units bound, the probes of §13, the reference pages, the skill page, the regenerated baseline. Proof: `check-gallery-coverage.py`, `check-dw-codes.py`, `check-diagnostic-messages.py`, `check-skill-page.py`, `check-reference-versions.py` and `check-stated-counts.py` green; the gallery's `world-write binding` line in the commit body.
10. **The closing round.** On the assembled feature branch, from a cold build: the whole test suite with no fail-fast; the gallery ladder — build, PackTest with the load check, the written-world check; both bot ladders, the critical path and the story worlds; the view jobs. Every red is repaired on the branch and the rung run again from the top. The pull request opens only after this round's last rung is green, with each rung's verdict and count in its body.

## Acceptance criteria

Checked against `4a58ec19f` and again against `main` at `512b9104`: none holds at either, and each is what implementation owes. Each states what it binds to.

1. **Nothing written, nothing changed.** A campaign whose content writes none of the four facts, declares no frame and no volume the content deals builds, at the feature's head, a tree that differs from the same campaign built at `main` as this branch last merged it (`512b9104`) only by `validation/world-writes.json`, which states zero; by the `dsl_version` each output echoes and the exported path's format number; by the manifest's hashes and its code list's six new codes; and by whatever §6.2's closures and the `kept` reading turn red or change, each such difference listed with the cell that caused it. Binds to every campaign among the engine's fixtures that builds at both revisions, the count printed beside the fixtures excluded and why.
2. **The forms table is held to the tree.** The test of §2.1 prints the clause ends of the four facts it enumerated from `commands-1.21.11.json`, the number a row reads and the number unread, the first equal to the sum of the other two; a row naming no path is red; a row reading no clause end is red.
3. **A target is one of five kinds.** For each form of §4.1, §8.3, §9 and §10, a generated clause with a named, an offset, a computed and a literal target is read as §2.1's table says; a literal one is `DW1171` at its line and column. Binds to the forms, their count printed, times four.
4. **Certainty.** A test holds, on functions written for it: a bare write line is certain; the same after `execute if`, after `execute as`, after a `return`, as a macro line, in a function called under `execute if`, scheduled, or named by a function tag is not; `execute positioned {{pos:…}} run` keeps it certain. Binds to one function per row of §3.
5. **Space is read, form by form.** For each form of §4.1, the gallery holds a line of it at a forced root, `validation/world-writes.json` holds its row as read with its step, and the cells it lays are the cells `possible` returns for it. For `set`, `fill` and a cleared `fill`, a generated pair of campaigns — the engine's verb, and the authored line — gives the same verdict from every route proof and the same region events.
6. **The vault.** The gallery's vault is shut before its `fill` and its far objective is reached after; with the `fill` line deleted the build is refused for the far objective; with the line moved under `execute if score` the build is refused by the code that judges a way a skippable beat opens, and its message names the function, the line and both remedies; a frame over the door's cells is `DW1011`. A loosening, in those words: this criterion said the door laid open in the piece is `DW1011`, which no vehicle can state (§13).
7. **The model covers what ships.** The widened test passes on the tree of every gallery point, printing the `space` lines it enumerated, emitted and authored apart, the lines covered and each bounded line with its frame; a planted authored `setblock` of a lever with no write behind it is red.
8. **Frames.** `delvec schema --stage quests` exports `frames[]` at `dsl_version` 0.93.0. A computed `setblock` with no frame is `DW1149`; with a frame it builds and its row says bounded and unproven. A forced leg through the frame is refused naming the frame; a shut way whose cells lie in a frame is refused by the shut model; a frame that lays a lever beside a door is `DW1047`. Each of `DW1172`'s three arms and `DW1173` is raised at its pointer and silent on the repaired document.
9. **The behaviour table.** `block-behaviour-1.21.11.tsv` holds one row per block of the pinned registry with the three new columns; `--check` is green; deleting one entry of a reading list makes the dumper exit non-zero naming the block; the two agreement tests of §6.1 pass and print what they compared; an id the table does not hold answers the most adverse value of each column. Binds to the registry's block count and, per column, to the blocks its measure found.
10. **Each closure is perturbed toward the vacuous shape.** A written water source beside an open floor floods it and a route across is refused; a written sand block over a pit closes the pit's column to passage and offers no footing; a written `fill` of air under a torch leaves the torch's cell possibly empty; a lamp laid lit is read lit and unlit; a door laid open is read open; a lily pad any kit hands, over open water, is read possibly laid and a shut way across that water is refused by the shut model. With each closure forced empty its test passes where it must red, asserted by a test that makes the perturbation. Binds to six readings.
11. **The entry atom.** The atom table's test counts one more clause end read. The gallery's lever, plate and target clauses are `entry` atoms in `validation/conditions.json`; the same clause over a cell some write reaches, over an iron door, and with two properties is opaque, each with its reason. The three perturbations of round 5 are red and green. Two plates in one `party` condition are `DW0850`. The exported `when` step carries each block to set, at format 22, and the harness refuses format 21.
12. **The body table.** `body-classes-1.21.11.tsv` holds one row per entity type of the pinned registry; `--check` is green; the two agreement tests of §8.1 pass and print the types compared; an id the table does not hold answers `solid: yes`, `moves: self`, `harms: strikes`, `changes_blocks: yes`.
13. **Selectors.** A unit test holds §8.2 on generated selectors: each of `@a`, `@e`, `@e[type=…]`, `@e[tag=<born>]`, `@e[tag=<shared>]`, `{{body:…}}` and `@s` under each executor reaches whom the rule says. A `kill @e[type=minecraft:zombie]` is `DW1150`; the same with a born tag builds.
14. **Bodies, holdings.** For `put-party`, `strike-here`, `affect-party` and `hand`, the commit that enters the form holds the verb-and-line comparison, and the agreement test of §11 passes for each form entered; a form not entered is refused with `DW1149` and named in the report. A `put-body` at a forced step makes the named place the body's post at every later step, in the ledger the cohabitation proof (`DW0896`) reads; a `take` of an item the story names is `DW1149` and of the content's own token builds; a member moved alone is `DW1149`.
15. **Harm.** `delvec schema` exports `dealt_by`. For the gallery's volume: the tick holds its membership lines after the condition tick and before the story's own; `delvec names gallery --json` lists its `caught` row; the selector agreement test passes; a generated PackTest reads the tag on a body inside and not on one outside. `execute as @a run damage @s 4` is `DW1174`; `execute as {{caught:…}} run damage @s 4 minecraft:out_of_world` is `DW1174`; an arrow made outside the volume is `DW1174` at the build; a volume with no line is `DW1175`; `kill @a` is `DW1149`. A forced leg through the volume is `DW0510`, as for a volume the engine deals.
16. **One account.** No proof under `crates/delvec/src` holds an arm for authored content: Space reaches every proof through `effect_writes` and `compiler::mayhold`, and the other facts through the one traversal. The criterion is a test that builds a campaign whose only source of each write is an authored line and one whose only source is the engine's verb, and holds the two ledgers of §11 equal; and the list of round 4, which names every proof that reads Space and which world it reads, none unlisted against the proofs the pipeline record of `compiler.md` enumerates.
17. **The gallery and the pages.** The units of §13 are bound in the gallery primary; the twenty probes are refused with their codes; the pages state what §13 lists; `check-dw-codes.py`, `check-diagnostic-messages.py`, `check-gallery-coverage.py`, `check-skill-page.py`, `check-reference-versions.py` and `check-stated-counts.py` are green.
18. **The debts are paid or stand named.** `docs/reference/authored-content.md` holds, for U1 to U8, the read site or the run that settled each, and for every table row entered as anything but its unread value, its read site.
19. **The closing round ran whole.** The pull request's body holds, for each rung of round 10, its verdict and its count from one cold build of the feature's head, none skipped.

## Measurements this spec states

Written into the commit bodies that land the implementation: the forms table's counts and the clause-end count re-measured by the test; per behaviour column, the blocks its measure found, the rows read and the rows unread; the body table's counts per column; the gallery's `world-write binding` line; the count of shipped `space` lines covered, emitted and authored; the lines the membership of a content-dealt volume adds per tick and the gallery's chain length before and after; the gallery's phase timing before and after the vault's write; the list of fixtures and gallery points the closures turned red.
