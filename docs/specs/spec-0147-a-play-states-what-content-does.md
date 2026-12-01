# spec-0147: A play states what content does — a sequence in the player's own inputs, from a gate the engine attains to a condition the engine keeps, proven with no server in everything but its outcome, taken by the proofs as a premise that is named, hashed and counted, and refused at staging until a trial has held it

- **Status**: Proposed
- **Depends on**: ADR-0041 (Draft), whose third step this is; spec-0144, whose `content/`, names and refusals it reads and widens nowhere; spec-0145, whose condition, gate views, `when` objective, `when` trigger and exported `when` step it builds on.
- **Ground**: written against `4a58ec19f` (`dsl 0.91.0`, `critical-path.json` format 20), the head of the integration of spec-0145 and spec-0146, read for: `crates/dsl/src/condition.rs` (`Standing`, `ConditionRead`, `Conditions::leaned_at_gate`, `awaited_terms`), `crates/dsl/src/gate.rs` (`Gate`, `to_act`, `to_abstain`, `GateConsumer`, `for_each_gate`), `crates/dsl/src/quest/effect.rs` (`Guard`), `crates/dsl/src/stack.rs` (`Stack`, `StackSiteKind`), `crates/dsl/tests/it/gate_consumers.rs` (`GATE_SITES`), `compiler::condition` (`TriggerStanding`, `trigger_standing`, `binding`, `ledger`), `compiler::flow` (`item_debts`, `trigger_debts`, the module record) and `docs/reference/delvec/compiler/flow.md`, `compiler/plan/path/mod.rs` (`Step`, `WhenOf`, `CRITICAL_PATH_FORMAT_VERSION`), `compiler/plan/path/mock.rs`, `compiler::bodies` (`BODY_USES`, `use_yielding`, `owed_uses`), `compiler::clickbox`, `compiler::eclipse`, `compiler::crosshair`, `nav::area_click`, `nav::fix_stances`, `nav/route` (the carries of a leg), `nav/world/body.rs` (`Footprint`), `emit/quest.rs` (`complete_<obj>`), `emit/trigger.rs` (`trig_<id>`), `harness/src/executor/` (`when.ts`, `mock.ts`), `harness/src/critical-path.ts`, `tools/creator/staging-gate.py` (`proof_refusals`, `refuse_unproven`, `write_admission`, `--stage-anyway`, `--coverage-only`), `tools/ci/check-gallery-stageable.py`, `crates/dsl/data/block-behaviour-1.21.11.tsv`, `crates/delvec/data/registries-1.21.11.json`, `harness/package-lock.json`, `docs/reference/doors-by-hand.md`, `docs/reference/press-answers.md`, `docs/reference/click-attribution.md`, `docs/reference/fishing-buckets-and-cat-coats.md`, `docs/reference/vehicles-animals-and-targets.md`, the gallery's `content/` and `conditions[]`; ADR-0041 §2, §4.3 to §4.7, §4.9, §4.10, §6 and §8; spec-0039, spec-0135.
- **What it is for**: a task that finishes when the party lands a blow with a blade whose enchantment the campaign wrote; a bell that a script counts the rings of; a creature scooped in one pond and wanted in another. In each the story must be able to finish, and what finishes it is something a script does when a player does something. After this spec the campaign says, once, what the player does and what then holds, and the build proves the party can get there, hold what it needs and reach what it acts on, takes the rest on the author's word, and says how many such words stand untested.
- **Research**: no craft question is decided here. Every rule states whether it is **[read]** (from data the repository vendors or pins, or from a record in `docs/reference/`, with the read site), **[authored]** (a decision of this spec) or **[unsupported]** (a statement about the pinned game that nothing in the tree establishes; §14 lists each with the round that owes its reading).
- **Numbers**: spec `0147`; `dsl_version` `0.92.0`; `critical-path.json` format `21`; `DW1159` to `DW1163`, five used (§11); `DW1164`, `DW1168`, `DW1169` and `DW1170` are returned unused.
- **Non-goals**: trials — the generator, `delvec trial`, `validation/trials.json` (ADR-0041 step 4); the bot performing a play's steps (step 7); any authored write of the world, a body, a holding or a harm, which spec-0144 refuses and this spec leaves refused (step 6); a play's outcome on a body (§3.3); a `go` the reach graph cannot prove (§5.2); breaking and placing a block (§2.3); a play through a container's screen or a typed command (§2.3); restating any verb as a play (§10).

## 1. What a play is **[authored, under ADR-0041 §4.6]**

A play is a declared object of the stage-5 document, beside `conditions[]` and `triggers[]`:

```
plays[] { id: "play/<kebab>", given?: gate, steps: [ step, … ], then: { condition: "condition/<id>" }, within: ticks, note? }
```

- `id` is a `PlayId`, unique in the campaign.
- `given` is the one gate, carried as the `Guard` an effect's `when` carries: flags required and forbidden, comparisons, conditions. `Play` is the eleventh consumer class. It adds a gate site and no declaring schema: `given` is the one `Guard`, which `gate_consumers.rs` already counts, so the schema holds 13 declaring schemas before and after (measured) and the consumer classes go from 10 to 11, `Play` among the `Guard`'s holders; the condition ledger names the site `when`, as it names every `Guard`. It is read against the party (`GateConsumer::evaluates_per_player` answers `false`), so a `player` condition in it is `DW0503`. Absent, the play may be performed from the first state of the story.
- `steps` is the sequence, one input of a player each (§2), at least one.
- `then` names the condition the play leaves true (§3.1). Every play has one: a play is performed for what it leaves true, and a stack a step yields on the way (§3.2) is a fact beside it, never the whole of a play.
- `within` is the number of game ticks, at least 1, after the last step by which `then` holds, and after any step by which that step's `yields` is held. The build proves nothing about it: whether a window is long enough is the designer's (ADR-0041 §1). It is part of what the premise says (§7) and of what is exported (§9).
- `note` is free prose for the author's own record, as a condition's is.

A play is a description and nothing else. It emits no command, no function and no entity: a campaign that adds a play to a build changes no byte of the player-facing datapack. What performs it is a player; what answers is the campaign's own content.

## 2. A step

### 2.1 The alphabet **[authored; each kind's input read]**

A step is one object with the tag `do` and the fields of its kind. Every kind is an input a player's client sends; none says what the input is for.

| `do` | Fields | The input | What the game runs |
|---|---|---|---|
| `go` | `to`: a place | the movement packets (`position`, `position_look`, `player_input`; `vehicle_move`, `steer_boat` when mounted) | the body moves; a block with `touch` in its `set_by` is set by a body in it |
| `look` | `at`: a place or a body | `look` | nothing of its own |
| `hold` | `item` | `held_item_slot` | the main hand holds the stack |
| `use-item` | `item`, `for?`: ticks | `use_item`, and `block_dig` to release a use held `for` ticks | `ServerPlayerGameMode.useItem`: the item's own use, in the air |
| `use-block` | `at`: a place, `with?`: an item | `block_place` | `ServerPlayerGameMode.useItemOn`: the block's `useItemOn` with the held stack, then its `useWithoutItem`, then the item's use on the block |
| `use-body` | `body`, `with?` | `use_entity`, interact | `Player.interactOn`, the body's own interaction |
| `strike-body` | `body`, `with?` | `use_entity`, attack | the player's attack on the body |
| `mount` | `vehicle`: `vehicle/<id>` | `use_entity`, interact, on the vehicle | the party member rides it |
| `dismount` | | `player_input`, `shift` | the rider leaves the seat |
| `sneak` | `held`: `true` or `false` | `player_input`, `shift` | the body sneaks until released |
| `jump` | | on foot, none of its own: the client's physics makes the jump and the movement packets report it; mounted, `entity_action`, START_RIDING_JUMP | the body jumps where it stands; mounted, the vehicle's `handleStartJump` |
| `drop` | `item`, `all?` | `block_dig`, drop | the stack, or one of it, leaves the hand as an item on the ground |
| `wait` | `ticks` | none | the game runs |

Beside its own fields a step may carry `granted` and `yields` where §2.4 and §3.2 admit them, and a `note`.

- **A place** is `anchor/<id>`, `area/<id>` or `node/<id>`; **a body** is `npc/<id>`, `actor/<id>` or `wave/<id>`; each is resolved by the function that resolves the same id under a name of spec-0144 §4, so a step and a line of content that name one thing mean one thing. An agreement test asks both of every place and body the gallery declares.
- **`with`** states what the main hand holds when the act is made; absent, the hand is empty. It is stated on the act and never inferred from a `hold` before it: the caller knows it. `hold` is the input of holding a thing with no act, which a condition's `holding` atom reads.
- **An act carries its own leg.** `use-block`, `use-body`, `strike-body`, `mount` and `look` are made from a stance the build finds (§5.3); the body walks there from where the step before left it. A `go` is for being somewhere: in a box a condition reads, on a block a body sets by touching it.
- **A play begins at its first step's stance** and ends where its last step leaves the body. The leg into the first stance is the path's that performs it (§5).
- **A play ends on foot**: every `mount` has its `dismount` before the last step ends.

### 2.2 The inputs of the pinned game, and where each went **[read; the classing authored]**

**[read]** `harness/package-lock.json` pins `minecraft-data` 3.112.0, whose `pc/1.21.11/protocol.json` lists the packets a 1.21.11 client sends in play: 66, a number to verify. `player_input` carries the flags `forward`, `backward`, `left`, `right`, `jump`, `shift`, `sprint`; `entity_action` the actions `leave_bed`, `start_sprinting`, `stop_sprinting`, `start_horse_jump`, `stop_horse_jump`, `open_vehicle_inventory`, `start_elytra_flying`; `use_entity` a target, a `mouse` value, a hand and a `sneaking` flag; `block_place` a hand, a cell and a face; `block_dig` a `status`, a cell and a face.

**[authored]** Every one of the 66 is classed once, by a table in `docs/reference/authored-content.md` that a test holds to the pinned list in both directions:

| Class | Packets | In the alphabet as |
|---|---|---|
| Moving and looking | 10: `position`, `position_look`, `look`, `flying`, `player_input`, `vehicle_move`, `steer_boat`, `entity_action`, `teleport_confirm`, `abilities` | `go`, `look`, `sneak`, `jump`, `dismount`; sprinting is how fast a `go` is made and is no step |
| Acting on the world | 6: `use_item`, `block_place`, `use_entity`, `block_dig`, `arm_animation`, `held_item_slot` | `use-item`, `use-block`, `use-body`, `strike-body`, `mount`, `hold`, `drop` |
| A screen | 14: `window_click`, `close_window`, `select_trade`, `craft_recipe_request`, `enchant_item`, `name_item`, `set_beacon_effect`, `edit_book`, `update_sign`, `select_bundle_item`, `set_slot_state`, `recipe_book`, `displayed_recipe`, `advancement_tab` | nothing (§2.3) |
| Words | 7: `chat_message`, `chat_command`, `chat_command_signed`, `custom_click_action`, `tab_complete`, `message_acknowledgement`, `chat_session_update` | nothing (§2.3) |
| Picking, and the tools of creative mode, an operator and a spectator | 17 | nothing: a delve's player is none of them |
| The session | 12: `keep_alive`, `settings`, `client_command` and the rest | nothing: no content reads them |

`arm_animation`, the swing of the arm, is no step of its own: the client sends it with every blow, so the record lists it under `strike-body`, in the acting class, and no kind of the alphabet is made of it alone.

ADR-0041 §4.6 lists: go to a place, look at, use the held item, use a block, use or strike a body, break or place a block, sneak, jump, mount and dismount, drop, select a slot, wait. Against the table: every entry but one is in §2.1 (`hold` is the selecting of a slot); one entry waits (§2.3). The game has one more input on a block, a strike, and it waits too (§2.3).

- **A blow on a block reaches nothing in a delve.** **[read: `docs/reference/authored-content.md`, *Record: a blow on a block*: `ServerPlayerGameMode.handleBlockBreakAction`, `Player.blockActionRestricted`]** `crates/dsl/data/block-behaviour-1.21.11.tsv` names three block ids set by a strike (`strike` from `BlockBehaviour.attack`), and the handler in front of that answer returns, for an adventure-mode player, unless the main hand's stack carries a `can_break` that admits the block — a component no campaign stack carries (`DW1149`). So no block's answer to a blow runs, and the alphabet has no strike on a block (§2.3).
- **What a use on a block does.** **[read: `docs/reference/doors-by-hand.md` §3, `docs/reference/press-answers.md` §5]** The server reads the game mode once and refuses only a spectator; the block's `useItemOn` runs with the held stack and then, for an empty-hand answer, its `useWithoutItem`; only an answer that consumes the action is reported to an advancement (`minecraft:default_block_use` for the empty hand, `minecraft:item_used_on_block` and `minecraft:any_block_use` beside it in the pinned `trigger_type` registry, 58 entries); a sneaking use with an item in hand is not reported.
- **What a use or a blow on a body does.** **[read: `docs/reference/click-attribution.md` §3, `docs/reference/fishing-buckets-and-cat-coats.md` §1]** `Player.interactOn` refuses only a spectator and reaches the body's own `mobInteract`; a blow on an `Invulnerable` living body fires no criterion and a use on a body whose kind has no interaction fires none; a `minecraft:interaction` entity reports both to the player who made them.
- **What a use in the air does.** **[read: `docs/reference/fishing-buckets-and-cat-coats.md` §3]** `ServerPlayerGameMode.useItem` refuses only a spectator before the item's own `use`.
- **What a step can change in the world.** **[read: `docs/reference/authored-content.md`, *Record: what a step can change in the world* (U2); unsupported for what a launched entity does]** An adventure-mode player breaks and places no block by hand (`Player.blockActionRestricted`, `docs/reference/doors-by-hand.md` §3). A use on a block places and breaks nothing for such a player whose stack carries no `can_place_on`, for every item (`ItemStack.useOn` returns before `Item.useOn`), a component spec-0144 §7 refuses. A use in the air is not behind that test: `PlaceOnWaterBlockItem` (`minecraft:lily_pad`, `minecraft:frogspawn`) places its block on the water it is aimed at with no ability read, and the client sends that use after a use on a block or a body that passes. So a step that uses holding one of those items — a `use-item` of it, a `use-block` or `use-body` `with` it — is a player's write of Space, step 6's, and `DW1160` refuses it. With that refused, the only block a performed step changes is one whose own state the input sets: an entry (spec-0146 §6), which the game changes and no claim reads before step 6. What an entity a use launches does where it lands — a splash potion, a wind charge, an arrow, a trident — is not read.

### 2.3 What is left out, and what it waits for **[authored]**

- **A blow on a block.** In a delve at this revision it reaches no block's answer (§2.2): the mode refuses it before the block is asked, as it refuses a break, and what lifts the refusal is a `can_break` no campaign stack carries. It waits with breaking and placing for content that writes the world (step 6). A debt, named; a document that states `strike-block` is refused as any unknown kind is.
- **Breaking and placing a block.** ADR-0041 lists them. In a delve at this revision neither can happen: the mode refuses both and the components that lift the refusal are refused (§2.2). They are a player's write of Space, which ADR-0041 §4.5 gives to step 6 with the entry as a readable atom; a step kind that every build must refuse would be a surface with no use. A debt against ADR-0041 §4.6, not a loosening.
- **A screen.** Taking from a container, trading and crafting are clicks on slots, a second alphabet, and what they change is Holdings. A container the story needs opened is the `collect` verb's. A play through a screen is a revisit trigger (§15).
- **Words.** A typed command and a dialog's button are the engine's own surface for talk; a campaign's content holds no dialog (spec-0144 §3).
- **The off hand.** Every act is made with the main hand. `press-answers.md` §5 reads that an off-hand press is never reported; nothing else about it is read.

### 2.4 Performed and granted **[authored, under ADR-0041 §4.6]**

A step is **performed** unless it says `granted: true`. A performed step is one a test body does exactly as written. A granted step is one that takes skill, luck or a creature's behaviour, and whoever runs the play applies its result by command and does not make the input.

- **What may be granted is what has a result the engine can apply.** A `go` may be granted: its result is the body at its stance, a teleport. A `use-item`, `use-block`, `use-body` or `strike-body` may be granted when it states a `yields`: its result is that stack in the party's hands. No other kind is granted, and a granted act that yields nothing is refused (`DW1160`): a grant with no result grants nothing.
- **What is proven of a granted step is its place and its means**, exactly as of a performed one: the route (§5.2), the stance and the click (§5.3), the item in supply (§5.4). Nothing is proven of its difficulty, and the count of granted steps is printed (§8).
- **A fight is not a granted step.** A body killed is the `kill` objective's, which is read with no premise; a play that follows a fight states the flag the fight sets in its `given`.

## 3. What a play leaves true

### 3.1 A condition **[authored]**

`then.condition` names a declared condition of either subject. It is the play's statement that, performed from a state where `given` holds, the condition holds within `within` ticks of the last step, for the party or for the member who performed it.

A condition the engine derives needs no play and takes none: a `then` over a condition whose standing is story-only or derived is `DW1163`, naming how the engine attains it. A premise never stands where a derivation exists.

### 3.2 A stack **[authored; the table read]**

An act (`use-item`, `use-block`, `use-body`, `strike-body`) may state `yields`: a `Stack`, the one stack type, so it is a stack site like any other (`StackSiteKind`, `for_each_stack`) and carries what a stack carries. It says the act leaves that stack in the party's hands.

- **Read, where the engine has the table.** **[read: `compiler::bodies::BODY_USES`, six rows, from `docs/reference/fishing-buckets-and-cat-coats.md` §5]** A performed `use-body` whose `with`, whose body's kind and whose `yields` item are a row of the table states nothing new: the yield is read, and it is no part of a premise.
- **Stated otherwise.** Any other `yields` on a performed step is part of the play's premise.
- **Applied, on a granted step.**

ADR-0041 §4.6 wrote the stack as a field of `then`. A stack a play yields in its first step is what its third step uses (the ADR's own second wish: the bucket that scooped the creature is the bucket poured), so the fact belongs to the step that yields it, and one fact has one home. The ADR's schema is corrected in the same branch (§15).

### 3.3 Not a body, in this step **[authored]**

ADR-0041 §4.6 gives `then` a third kind: a body, at a place. It is not in this step's format. No authored line moves a body before step 6 (spec-0144 §5.2 refuses the write), so a body moves in a play only by the game's own behaviour under a player's input — a lead, a boat, food held out — and what the proofs read of a moved body (the story states of `compiler::presence`, a census's box, the click boxes that follow a body) is the half of the model step 6's body table brings. A play whose point is where a body ends up states a condition over that place, as the ADR's second wish does, and the condition is what the story reads. A debt against ADR-0041 §4.6.

## 4. How a premise enters the proofs **[authored, under ADR-0041 §4.3 "Stated"]**

### 4.1 A fourth standing

Spec-0145 §4.3 gives a condition one of three standings. This spec adds one: a condition is **stated** when it is opaque and at least one play names it in `then`. `Standing` gains the variant, and `validation/conditions.json` and the `condition binding:` line count it beside the three.

A proof leans on a stated condition in two places, and they are the two where spec-0145 leans on a derived one:

- **A `when` objective** whose condition is stated is no longer `DW1157`. It is a claim (Completable) that rests on a premise.
- **A `when` trigger** whose condition is stated is an **act** (`TriggerStanding::Act`), where it was free: the party performs it by performing a play and waiting.

**A gate does not lean on it.** At a gate a proof leans only on a story-only condition (spec-0145 §5.1), for the reason given there, which a play does not change: a play shows the condition comes true, never that it stays true while something else is done. The remedy is spec-0145's: make the condition a `when` objective before the step, and gate on what it sets. An objective whose gate requires a stated condition is `DW1157`, as it is for any condition that is not story-only.

### 4.2 A play is an act a path performs

To the flow model (`compiler::flow`) a play is an act the party performs, with no bundle of its own: it sets no flag and writes no datum. What it changes is what its `then` and its `yields` say.

- **It is performable** at a step of a walked path when its `given` holds there, read through `to_act`: a term the gate does not lean on shuts it, as for every act. A comparison on a datum no ordered walk can date holds, as the replay refuses no comparison against one.
- **A path performs it where it is owed.** A step that waits on a stated condition — a `when` objective at its own step, a `when` trigger the path performs as an act — owes a play. A `when` trigger is owed a play only on a path that performs it: to pay a flag a later step of that path reads, or as a story world's entry deed; a path that does not perform the trigger owes nothing for it. The play that pays is the first, in the order `plays[]` declares them, that names the condition and is performable in front of the step. This is the path-performs-what-it-reads rule (`docs/reference/delvec/compiler/flow.md`, *Debts*) with one more thing read and one more payer. A debt no play pays is `DW0204` on that path, naming the step, the condition, and each play that names it with the term of its `given` that does not hold.
- **A step that presents an item owes its supply**, and a `yields` is a supply: `Flow::item_debts` credits each `yields` of a play the path has performed, as it credits the `give-item` of a trigger the path performs. A play is never performed for its `yields`: the item rule reports a debt and does not search for a payer, and this spec does not change that.
- **A play no exported path performs is refused** (`DW1161`): nothing awaits its condition, or its `given` holds at no step where it is owed. The paths are the exported critical path and every story world's. A declared thing that does nothing has not worked (ADR-0041 §4.8).
- **To a proof that needs a thing not to happen**, nothing is new. A `when` trigger that is an act is read as every elective ambient act is: possibly fired at any state its gate allows. A stated condition on a gate is absent to `to_abstain`, as any condition the gate does not lean on is.

### 4.3 Which claims may rest on a play

Of the ten claims of ADR-0041 §1, three may rest on a premise in this step, and each through a surface that exists:

| Claim | Rests on a play where | Through |
|---|---|---|
| Completable | a `when` objective waits on a stated condition | the objective's step, the play in front of it |
| Attainable | a `when` trigger over a stated condition sets a flag, writes a datum or opens a way another claim needs | the trigger as an act: credited where a path performs it, by the rules every act has |
| Performable | a step presents an item only a `yields` supplies | `Flow::item_debts` |

Reachable, Shut, Returnable, Protected, Told, Concealed and Present rest on no premise: a play changes no cell, moves no body and harms nobody as far as any proof reads (§2.2, §3.3), and a way a `when` trigger's bundle opens is opened by the engine's own effect, read as it is today.

## 5. What the build proves of a play, with no server **[authored; each proof names what it rests on]**

A play is proven **where it is performed**: for each exported path, at each position the path performs it, in the story state the walk holds there and in the world as the dated region model has it there. So the `given` is attained by the walk that reaches the step, and no second notion of a play's state exists. Each proof below is asked per performance; the binding (§8) counts performances and prints the zero.

### 5.1 The `given`

Held by `to_act` at the step, as an act's gate is (§4.2). **Rests on**: the walk and the debts of `compiler::flow`, unchanged. Its own terms are judged as every gate's are: a reference that names nothing is `DW0112`, terms that cannot hold together are `DW0847`.

### 5.2 Each leg

Every step that stands somewhere — a `go`, and each act's own leg — is a leg from the stance the step before left to its own, for the body the step is made as.

- **The body is decided by the play's own steps**: a member on foot; between a `mount` and its `dismount`, the rider of that vehicle, proven as spec-0135 proves a ridden leg (`nav::vehicle`, the pair's footprint and its medium). ADR-0041's `as` field is not in the format: the body a `go` is made as is a fact the `mount` before it has already stated.
- **The first leg** is from where the path stands when it performs the play.
- **A `go`'s stance** is the anchor's own cell for a point anchor, and for a box the standable cell of it the route reaches, chosen as a `when` step's is (`nav::fix_stances`).
- **The leg out.** From where the play's last step leaves the body, the leg to the position of the step it is for is judged too: the exported play's `transport` is where the party goes on from.
- **Rests on**: the route proofs (`nav/route`, `DW0311` and its family), which gain a play's legs as legs of the step that performs it: each is judged by the route proof's one leg judge (`nav::route::leg::judge_leg`), in the world the path walks a leg into that step in. The waypoint export and the proofs that read a path's positions are not widened: a play's legs are exported as its steps' stances, not as waypoints. A leg that fails names the play, the step and the cause, as a path's leg does. **New**: nothing in the proof; the play's steps as a source of legs.
- **A granted `go` is proven like a performed one.** ADR-0041 §6 F1 lets a `go` the reach graph has no movement for be asserted. That is not in this step: every `go` is a route the reach graph proves, or the build refuses. Nothing a campaign can hold at this revision moves a body in a way the graph lacks — a glider, an impulse, a mount with `data` are each refused by spec-0144 — and an asserted leg would make Reachable, Returnable and Shut rest on a premise in every later state of the world. It is owed with the content that needs it. A debt against ADR-0041 §6 F1.

### 5.3 Each act's target

For `use-block`, `use-body`, `strike-body`, `mount` and `look`, three things, in the state the step is made in:

- **The target is there.** A place resolves to a cell or a box of the assembled world. A body stands where the engine stands it (`click::standing`): an NPC and an actor at its mark, a body the story moves at the mark it starts from; a `wave/` body at its wave's anchor, boxed as its first mob. The story states of `compiler::presence` are not read in this step: a body the story has moved is proven at its mark, a debt named for the round that reads them.
- **There is a stance.** A standable cell the body reaches (§5.2) from which the target is within the reach the game gives the input and the line to it is clear. For a box, some cell of it takes the click (ADR-0041 §5, second wish): a use or a blow on a block lands on a block, so the target is the solid cell of the box nearest its centre column at its floor (ties by cell), and that cell is exported as the `tile`; a `look` at a box is aimed at the whole box. `nav::area_click` is not asked: it proves the interaction tiles of an `interact` over an area, which a play's block input does not meet. For a body, by the body's box as `compiler::eclipse` builds every affordance's. From a seat, by what a seated rider reaches (`docs/reference/vehicles-animals-and-targets.md` §15).
- **The click meets the target first.** **[read: `compiler::clickbox`, the tie-break; `docs/reference/click-attribution.md` §5]** The engine stands click boxes of its own: an NPC's dialogue box and an actor's answer box enclose their bodies, and a press the engine boxes is taken by its box. A step whose click meets something else first — a block, another body, a box of the engine's — is not the input its author wrote.
- **A box steps aside for a use a play states, while its window is open.** **[read: `compiler::bodies::owed_uses`, `emit::actor::actor_answer_box_stand`, `emit::objective`]** An answer box's window is keyed to the gathered `collect` that is owed the use, not to the tool: the collect's activation kills the box, its completion stands it again, and `spawn_actor_<id>` holds it aside while `#act_<obj>` is set and `dw.o_<obj>` is not — for every input while it is aside, not only the owed tool's. A play emits nothing (§1), so it opens no window of its own and cannot key one to itself; what its use shares is the window a collect opens. The window belongs to the box, not to the verb: `bodies::windows_for(campaign, actor, tool)` names the collects whose window admits a use with `tool` on `actor`, and a `use-body` whose `with` is that tool, on that actor, passes through the box at a performance where one of those collects is open in the walk's story state. Every other act on an answer box — an empty hand, another tool, a blow, a use while no such collect is open — and any act on an NPC's dialogue box meets the box first and is refused (`DW1162`). The click question answers what the game does (a box aside is absent for every input); the tool's key is the rule a play is held to on top of it.
- **`look` is proven as far as the first two**: the target is there and a stance sees it. No input follows it for a box to take.
- **Rests on**: `nav::area_click`, the affordance boxes of `compiler::eclipse`, `owed_uses`. **New**: one question asked of them — what a use or a blow from this stance at this target meets first — answered by one function for every act of every play — `compiler::click` (`meets` from one eye, `stance` over a walk, both over a `click::Scene` of the world, the bodies and the engine's boxes that stand in the step's state), which the press proofs that read no body or box (`nav::stance_cells`, `nav::interaction_stances`, `nav::area_click`, a rider's `nav::vehicle::eye_acts_on`) also ask, held to it by an agreement test — and `DW1162` when the answer is not the target or no stance exists. The message names the play, the step, the stance tried and what the click meets.

### 5.4 Each item

Every item a step names — `with`, `hold`'s and `use-item`'s `item`, `drop`'s — is in the party's hands in front of the step: by the supply `Flow::item_debts` already computes for the path up to the performing step, or by a `yields` of an earlier step of the same play. **Rests on**: `Flow::item_debts`, whose refusal is `DW0204` on the path, naming the play and the step. **New**: a play's steps as a reader of the supply and its `yields` as a source. The ledger (§8) records, per item, which supply answered — a kit, a `collect`, a `give-item` at its pointer, a `yields` at its step — because that is what a trial hands its test body (§12).

### 5.5 What is not proven

That the outcome follows. That a `yields` the table does not hold is yielded. That `within` is long enough. That a granted step can be done. That the play works from a state other than the one a path reaches it in, or for two members at once (ADR-0041 §4.10, 1 and 3; §6 F6). Each is the premise, and §6 and §7 are how it is kept in sight.

## 6. An untried premise **[authored, under ADR-0041 §4.6 "How the two fit"]**

A play is one **premise**: that, performed from a state where its `given` holds, its `then` holds within `within` ticks, and each `yields` a performed step states and the table does not read is held after that step.

- **To `delvec validate` and `delvec build`** a premise is taken as true. The build's exit status does not depend on whether a premise has been tried: `delvec build` runs no Minecraft process (ADR-0005), and a build that refused every untried premise could never produce the tree a trial runs on. The build prints the count on its own line, last among its binding lines: `premises: N stated, 0 tried, N untried — staging refuses this build` when N is not zero, and `premises: 0 stated` otherwise.
- **In this step every premise is untried.** No trial exists; the count of tried premises is zero by construction and is printed as zero, not omitted.
- **To staging.** `tools/creator/staging-gate.py` reads the build's `validation/plays.json` (§8) and refuses a build that holds an untried premise, in the place it refuses a build not proven completable (`proof_refusals`): one reason per premise, naming the play, its hash, and what rests on it. The reason is a proof refusal, so it stands whatever the bot's run report says, and it is not asked under `--coverage-only`, which judges the ledger of findings alone — the gallery, which is never staged, is judged as before. A build tree whose manifest lists the code set of this spec and holds no `validation/plays.json` is refused as unreadable, never read as zero premises.
- **The override.** `--stage-anyway "<reason>"` overrides this refusal as it overrides every other: each premise it overrode is printed on its own line and recorded in the admission token's `override.refusals`. The token gains `proven.premises`: the count stated, tried and untried, and the SHA-256 of the `validation/plays.json` it was read from.
- **To a release.** A release is cut from the whole ladder run cold (ADR-0041 §4.9), whose staging step is run with no override. So a campaign that holds a play cannot be released by an engine at this step, and can be looked at under the override. That is what "every premise untried" means, and it is stated on the creator's page in those words.

## 7. A premise's identity **[authored]**

A premise is named by its play's id and identified by one hash, written by `delvec build` (coordinates do not exist at `delvec validate`): the SHA-256 of the canonical form (`dsl::canonical`) of one object with four members.

- `play`: the play's declaration as the document holds it.
- `conditions`: the declaration of every condition its `given` and its `then` name, by id.
- `content`: the SHA-256 of the list, in path order, of every file under `content/` with the SHA-256 of its shipped bytes (`validation/content.json` holds the same pairs). Every file, because which of them answers an input is control flow, and the engine does not read control flow (ADR-0041 §4.3, "Nothing else").
- `stands`: for the first performance on the critical path, or on the first story world's path that performs it when the critical path does not, each step's stance, its target's cell or the body's selector, and the block state of every cell the stance and the target occupy — the stance's cell with the cell under it and the cell over it, and a block target's cells — in the world as the path holds it at the performance.

The hash covers what a trial of the play would read of the campaign and nothing of the instrument: no engine revision, no server jar, no clock. A trial ledger keyed by this hash (step 4) names its instrument in its own rows, and adds no field to this step's records. A change to a condition's clause, to any content file, to a block under the play's feet or to the play itself moves the hash; a change elsewhere in the story or the world does not.

## 8. The ledger **[authored, under Vacuity]**

`delvec validate` and `delvec build` print `play binding: P play(s) — S step(s) (by kind), g granted; performed at M site(s) on N path(s); L leg(s) proven, C click(s) proven, I item(s) in supply (by source), W window(s) opened; yields: r read, s stated, a applied; K condition(s) stated`, zeroes included; `delvec validate` prints the counts that need no world and says which it left to the build. The build prints the `premises:` line of §6 and writes `validation/plays.json`: the counts, and a row per play with its id, its premise hash, what rests on it (each objective, trigger and step, by pointer), each performance (path, position, the stance and target of each step, the supply of each item), each step's kind and whether it is performed or granted, and the SHA-256 of the canonical form of the row.

`validation/plays.json` is one object: `stated` (the plays declared), `counts` (the build's counts of the `play binding:` line), and `plays`, one row per play in the order `plays[]` declares them. A row is `{ "id": "play/<kebab>", "premise": "<64 hex>", "rests_on": [ "<pointer>", … ], "performances": [ … ], "steps": [ { "do": …, "granted": bool }, … ], "sha256": "<64 hex>" }`, where each `rests_on` entry is the id of an objective or a trigger, or the JSON pointer of a step, that reads the condition the play leaves true. The staging gate reads `stated`, `plays[].id`, `plays[].premise` and `plays[].rests_on`; it counts the rows and refuses a record whose `stated` disagrees with them, whose ids repeat or whose hash is not 64 hex digits, and it asks the trial ledger about each `premise`. The record carries no `tried` and no `untried` count: a byte of the build depends on nothing outside the build tree, and the trial ledger owns whether a premise is tried; the `premises:` line computes its counts where it prints them. The SHA-256 of the file's bytes is `proven.premises.plays_sha256` in the admission token. A campaign that declares no play prints both lines with zeroes and writes the file with no row.

## 9. The exported path **[authored]**

`critical-path.json` and each `validation/world-path-*.json` move to format 21. One step kind is added, `play`, in front of the step that owes it. The wire tag of a step is `action`, as for every step of the format, and every step carries `pursuers`:

```
{ "action": "play", "play": "play/<id>", "premise": "<sha256>", "for": { "objective": … } | { "trigger": … },
  "given": [ term, … ], "within": ticks, "transport": [x, y, z],
  "steps": [ step, … ],
  "then": { "condition": "condition/<id>" },
  "grant": { "function": "<the engine's own function for what the play is for>", "before": [ term, … ], "after": [ term, … ] },
  "pursuers": [] }
```

A `term` is the scoreboard term a `mock` step carries (`{objective, holder, min, max, negate}`), `grant.function` is namespaced as a `mock` step's is, and `after` is never empty and pairs with `before` term for term. Each step of `steps` is one input of §2.1, resolved:

```
{ "do": <the thirteen>, "granted": bool,
  "stand"?: [x, y, z],
  "target"?: { "cell": [x, y, z] } | { "area": { "lo": [x, y, z], "hi": [x, y, z] }, "tile": [x, y, z] } | { "body": "<selector>" },
  "item"?: "minecraft:…", "for"?: ticks, "aboard"?: "vehicle/<id>", "held"?: bool, "all"?: bool,
  "yields"?: stack }
```

`stand` is the stance, `target` what the input acts on (`tile` is the cell of an area that takes the click), `item` the held item of `hold`, `use-item` and `drop` and, on an act, its `with`, `for` the ticks of a held `use-item` and of a `wait`, `aboard` the vehicle a `mount` boards and the one every step made while mounted is made on, `held` a `sneak`'s state, `all` a `drop` of the whole stack, `yields` the stack the act leaves in the party's hands, as the document writes a `Stack`. A kind takes exactly the fields it needs: `go` a `stand` (and may name its `target`); `look`, `use-block`, `use-body`, `strike-body` a `stand` and a `target`; `mount` a `stand`, a `target` (the vehicle's body) and `aboard`; `hold` and `drop` an `item`; `sneak` a `held`; `wait` a `for`; `dismount` and `jump` none. `granted` is true only on a `go`, or on an act that states a `yields`.

- **Everything a performer needs is in the step**: every stance and target is resolved, every term is a scoreboard term as a `mock` step's is, `transport` is where the party goes on from. Step 7 changes the harness and not this record.
- **The `when` step that follows is unchanged.** A `when` objective's step, or the `when` step of a trigger performed as an act, stands after the play exactly as spec-0145 exports it.
- **The harness, in this step, grants a play whole.** No executor performs a play's steps before step 7. At a `play` step the harness asks every `given` term and fails the step if one does not hold (the build proved it holds there); moves itself to `transport` and hands itself each `yields` by command, as it hands itself a gathered item today; runs `grant.function` between its `before` and `after` terms, as a `mock` step runs an act's function (`complete_o_<obj>` for a `when` objective, read by the objective's completion score; `when_<id>` for a `when` trigger, the trigger's own dispatch, which raises its latch and runs `trig_<id>`, read by the trigger's fired score `#trig_<id>` on `dw.sys`, which a later performance of the same trigger on the same path holds before as after); and records the play in the run report as `granted`, with its premise hash, never as performed. The run report states, under `plays`, the count of plays granted and the count performed (the second zero) and a row per play: its id, premise hash, what it is for, its step counts, the stacks handed and the verdict. The move is a `/tp` to the centre of the `transport` cell and a hand-over is `/give @s <item> <count>`: a key of a `yields` stack beyond `item` and `count` is not carried by that command, and the row names it under `bare`. A `when` trigger the grant has already fired is not owed a second marker: the grant's arrival is the step's own, so a performance past the first waits for no fresh one. This is ADR-0041 §4.6's granted step — a result applied by command, as a fight's is today — applied to the whole play until something can perform one.
- **A granted play is not a proof of its premise**, and nothing reads it as one: the staging gate's refusal of §6 reads the build, not the run.
- A harness handed a format it does not know, or a `do` it does not know, refuses, as it refuses an unknown step kind today.

## 10. A verb is left as it is **[authored, under ADR-0041 §4.7]**

No objective, effect or trigger of the format is restated as a play, removed or changed by this spec. A verb is content whose facts the engine has by construction, read with no premise and no trial; restating one as a play would add a premise where a derivation stands, which §3.1 refuses for a condition and which is no better for a verb. The thirteen step kinds of the exported path at the ground revision (a number to verify) stay; their collapse into the alphabet is step 7's, and a verb's promotion or deletion is ADR-0041 §4.7's and §7's, at the time. The one surface this spec touches that a verb first needed is the answer box's window (§5.3), which moves from the verb to the object.

## 11. The codes

New, each asserted by a test and by a probe (§13):

| Code | Tier | Refuses | Quantifier | Kind (ADR-0041 §4.8) |
|---|---|---|---|---|
| `DW1159` | validation | a play declared wrongly: an id malformed or repeated, no step, `within` below 1 | every `plays[]` entry | validity |
| `DW1160` | validation | a step that is not one input as written: a field its kind does not take, or one it needs that is missing; `granted` on a kind that has no result to apply, or on an act with no `yields`; `yields` on a kind that is no act; a `mount` while mounted, a `dismount` with no `mount` before it, a play that ends mounted; a `sneak` released that was not held; a use made holding a stack whose use in the air places a block (§2.2) | every step of every play | validity |
| `DW1161` | analysis | a play no exported path performs | every `plays[]` entry, over the critical path and every story world's path | claim (declared and inert) |
| `DW1162` | build | an act with no stance its click holds from, or whose click meets something other than its target first | every act step, at every performance | story completability (Performable) |
| `DW1163` | validation | a `then` over a condition the engine derives | every play with a `then` | validity |

Widened, each keeping its number, its tier and its kind:

| Code | Gains |
|---|---|
| `DW0112` (validity) | a play's references: the condition of `then`, a place, a body, a vehicle |
| `DW0143`, and every code that judges a stack (validity) | `yields` as a stack site; `DW0143` also an item a step names in `with` or `item` |
| `DW0503` (validity) | a `player` condition in a play's `given` |
| `DW0847` (validity) | a play's `given` |
| `DW1156` (claim, declared and inert) | a condition only a play's `then` names is read by nothing: the play does not count as a reader |
| `DW1157` (story completability) | loses the `when` objective over a stated condition; its message for an opaque one names the remedy that now exists, a play |
| `DW0204` (story completability) | a step that waits on a stated condition no performable play pays; an item a play's step names that nothing supplies |
| `DW0849` (story completability) | a play's `yields` is a supply, of every class, as a `give-item` is |
| `DW0311` and its family (story completability) | a play's legs |
| `DW0201`, `DW0202`, `DW0203`, `DW0858` (story completability) | a `when` trigger over a stated condition as an act; where one of them fails for want of it, the message names the trigger, its condition and the play |

No code is added for an untried premise: it is not a defect of the documents, and the build does not refuse it (§6). No craft code is added.

## 12. Where the line falls against steps 4 and 7

- **Step 4 (trials) gets**, from records this step writes and does not change: the premise's id and hash (§7); per play, everything a generated test needs — the lowered `given`, each step with its stance and target resolved, each item with the supply that answered it, each `yields`, the `then` with the score the engine keeps the condition by (`{{score:condition/…}}`'s expansion), `within`; and one seam in the staging gate, the function that says whether a premise is tried, which answers `false` for every hash here. Step 4 owes: the generator, `delvec trial`, the ledger keyed by the hash, that function's body, the cell comparison of ADR-0041 §4.6, and the check of a JSON resource's structure by the first trial's load log. The name `trial` is already borne by the records under `docs/trials/` and by `tools/ci/check-trial-verdicts.py`, which judge something else; step 4 settles the names.
- **Step 7 (the bot performs plays) gets** the `play` step of §9 whole. It owes: an executor per `do`, the removal of the whole-play grant, and the collapse of the step kinds.
- **Step 6 (content that writes the world) gets** three debts named here: a body as an outcome (§3.3), breaking and placing as inputs (§2.3), and an asserted leg (§5.2), each with the reason it waits.

## 13. The gallery, the names, the pages

**The gallery** **[authored, under spec-0039]**. `delvec schema --stage all` exports `plays[]`, the step with its thirteen kinds, `granted`, `yields`, `then`, `within`, and `given` as a gate site. The gallery primary binds, on content it already holds (the Tide Spark's `post_attack` counts each blow in a score of the campaign's own): a play of the blade — `hold` it, `strike-body` a body of a wave with it — whose `then` is a condition on that score, awaited by a `when` objective on the main line; a second play whose `then` a `when` trigger awaits, the trigger an act that sets a flag an optional quest needs — a flag only an elective act sets is a story fork, so the gallery declares it as a branch point (`DW0480`) — and, between them, a step of each of the thirteen kinds, a granted `go`, a granted act with its `yields`, a `yields` the table reads, a `yields` it does not, a `given` with a term of each of the gate's four fields, a mounted leg on a vehicle the gallery declares, and a `use-body` through an answer box's window. Each unit is accepted by perturbing it and checking an emitted byte moves: the play emits nothing into the datapack, so the byte is in `validation/plays.json` or in the exported path's `play` step, both written under the build tree, and the coverage gate names which.

Refusal probes, each the primary plus one declared edit, one per arm of §11's validity codes and one per code it widens: `a-play-with-no-steps`, `a-play-with-no-time-to-come-true`, `a-play-named-out-of-form` and `a-play-named-twice` (`DW1159`, its four arms), `a-granted-look`, `a-grant-that-grants-nothing`, `a-ride-nobody-mounted`, `a-play-that-ends-in-the-saddle`, `a-step-with-a-field-of-another-kind`, `a-yield-from-no-act`, `a-mount-while-mounted`, `a-sneak-released-unheld` and `a-lily-pad-used-in-the-air` (`DW1160`, its nine arms), `a-blow-on-a-block` (`DW0100`, the kind §2.3 leaves out), `a-play-nothing-waits-on` (`DW1161`), `a-blow-the-dialogue-box-takes` and `a-use-from-behind-a-wall` (`DW1162`), `a-play-for-what-the-engine-derives` (`DW1163`), `a-play-toward-a-condition-nobody-declared` (`DW0112`), `a-play-given-a-members-condition` (`DW0503`), `a-step-with-a-blade-nobody-has` (`DW0204`), `a-play-across-a-gap` (`DW0311`), `a-task-gated-on-a-stated-condition` (`DW1157`), `a-condition-only-a-play-names` (`DW1156`).

A step owed a play no state on the path can start (`DW0204`, §4.2) has no gallery probe: the gallery records outcomes, and a `when` objective on the main line that no play can pay makes every story world incoherent, so `delvec validate` refuses the record lines no world shows (`DW1104`) before the analysis reaches the path; the arm is asserted by the round-4 test over a campaign that records nothing.

**`delvec names`** owes no new row: every place and body a step takes is an id of a row it prints, and a vehicle and a condition are declared in the document the play is written in. What it owes is the agreement test of §2.1.

**The pages.** `docs/reference/compiler.md` gains the stage-5 row `plays[]`, the two binding lines, `validation/plays.json`, the format-21 `play` step and the staging refusal; each new code has its row on the page of the module that declares it (`docs/reference/dsl/play.md` and `docs/reference/delvec/compiler/play.md`, with their modules). `docs/reference/authored-content.md` gains the creator-facing section — what a play is, the thirteen inputs, performed and granted, what the build proves and what it takes on the author's word, that a build with a play is not staged until a trial exists — and, as its record half, the packet table of §2.2 and each reading of §14 with its read site. `docs/reference/delvec/compiler/flow.md` gains the play as an act and as a payer; `docs/reference/dsl/condition.md` the fourth standing; `docs/reference/tools.md` the staging gate's premise refusal and the harness's whole-play grant. The `/new-delve` page gains, in its content step (`references/quest-capabilities.md`), one mandatory move — where a task or a flag the story needs rests on what a script does, state the play, taking every place, body and item from `delvec names` and the documents — and in `references/hand-over.md` the premise refusal and its override, and in `references/ladder.md` that a granted play in the run report is not a pass of its premise. `docs/demo-levels.md` gains the row of the level a play is looked at on, since no map in progress holds one. Nothing about a play is a question to a person.

## 14. What is read, what is unsupported, and who owes it

Read, with the site: the 66 packets and the fields named in §2.2 (`minecraft-data` 3.112.0 as `harness/package-lock.json` pins it); `set_by` and its four inputs (`block-behaviour-1.21.11.tsv`, spec-0146 §6); the use paths on a block, a body and the air, and the two adventure-mode refusals (`doors-by-hand.md`, `press-answers.md`, `click-attribution.md`, `fishing-buckets-and-cat-coats.md`); the criteria the game reports a player's acts by (`registries-1.21.11.json`, `trigger_type`); the body uses that yield a stack (`BODY_USES`); that a box of the engine's takes a click meant for the body under it (`compiler::clickbox`, `compiler::bodies`).

Unsupported, each owed by a named round before anything is entered as measured, with its read site in the pinned jar or a run on the pinned server recorded in `docs/reference/authored-content.md`:

- **U1** what the values of `block_dig`'s `status` and `use_entity`'s `mouse` mean: which is the start of a strike, a drop of one, a drop of all, the release of a held use, an interact and an attack. The protocol table names the fields and not the values. Read in round 3, from the pinned jar, into `docs/reference/authored-content.md`: `block_dig` 0 starts a strike, 3 drops the stack, 4 drops one, 5 releases a held use; `use_entity` 0 interacts, 1 attacks, 2 interacts at a point.
- **U2** that every item's use on a block that would place or break is refused to an adventure-mode player without `can_place_on` or `can_break`, beyond the bucket that is read. §2.2's statement that a performed step changes no block but an entry's own state rests on it. Read by round 2 (`docs/reference/authored-content.md`, *Record: what a step can change in the world*): it holds for a use on a block, for every item; a use in the air places a lily pad or frogspawn, which §2.2 now refuses; what a launched entity does where it lands stands unread.
- **U3** the reach the game gives a use and a blow, on a block and on a body, on foot. The engine has constants for both that its click proofs use; whether they are recorded with a read site is for round 2 to establish, and to read if not. Read by round 2 (`docs/reference/authored-content.md`, *Record: what a click reaches*): the client's pick, 4.5 to a block and 3.0 to an entity for a use and a blow alike, an entity met first beyond its reach a miss; a blow with a stack carrying `minecraft:attack_range` (a spear) is picked by that component's range, which stands unread.
- **U4** that a `use_item` held and released is what a bow, food and a spyglass take. Nothing is proven from it: `for` is exported and no proof reads it. Owed by nobody, and stands named.

## 15. What it changes in ADR-0041, and what it does not prove

- **Corrected in ADR-0041 §4.6, same branch**: the schema's steps state the held item on the act (`with`) where it wrote `use-item … on`, state a yielded stack on the step that yields it where it wrote `then.holds`, and carry no `as`, the body being the `mount`'s.
- **Narrower than ADR-0041, as debts**: no body in `then` (§3.3); no breaking or placing, and no blow on a block (§2.3); no asserted leg (§5.2, ADR-0041 §6 F1).
- **Not proven, and said so**: §5.5.
- **A loosening, in those words**: a `when` objective over a condition the engine cannot read is no longer refused when a play states the condition. What replaces the refusal is a premise the build counts and staging refuses.
- **The alphabet narrowed, in those words**: acceptance criterion 2 binds to thirteen kinds where it bound to fourteen. A blow on a block was admitted on the block-behaviour table's `strike` rows; the handler in front of them refuses an adventure-mode player's blow before the block is asked (§2.2), so the kind left the alphabet and waits with breaking and placing (§2.3).
- **Revisit**: a campaign needs a play through a container's screen; the premises of a real campaign cluster on one `yields` the table could read; a play is wanted for its `yields` alone, with no condition to leave true.

## 16. The implementation cut

One feature branch, `feature/plays`; each round keeps its own branch and enters by a local merge. Rounds 1, 2 and 3 share no file and run together. Rounds 4 and 5 need round 1 and run together. Round 6 needs rounds 2 and 4. Round 7 needs rounds 3, 5 and 6. Round 8 is last.

1. **The play in the documents.** `plays[]` at `dsl_version` 0.92.0: `PlayId`, the step and its thirteen kinds, `given` as a gate site with its consumer class, `yields` as a stack site, the reference checks, `DW1159`, `DW1160`, the widened `DW0112`, `DW0503` and `DW0847`, the schema export, the half of the `play binding:` line that needs no world. Proof: each code raised at its pointer and silent on the repaired document; `gate_consumers.rs` at 13 declaring schemas and 11 consumer classes, `Play` a holder of the `Guard`; a campaign with no play builds a tree that differs only as acceptance criterion 1 says.
2. **What a click meets first.** No change of format. The one function of §5.3 over the world, the bodies and the engine's own boxes, for a block, a box and a body, on foot and from a seat; `owed_uses` taking a use from a caller that is not a `collect`; U2 and U3 read into `docs/reference/authored-content.md`. Proof: for every press the gallery declares (each `interact`, each `use` and `strike` trigger, each gathered `collect`'s use) the function answers the stance and the target the existing proof found, the count printed; a planted box in front of a target is named; the gallery's whole build is byte-identical before and after.
3. **The gate and the bot read a play.** `staging-gate.py`: the premise refusal, its override line, `proven.premises`, the unreadable-ledger refusal, the seam for step 4. `harness/`: format 21, the `play` step's parser, the whole-play grant, the run report's counts; U1. Each against a committed fixture of `validation/plays.json` and of a format-21 path written from §8 and §9. Proof: the gate's tests in both directions (a premise refuses, no premise admits, the override prints each); the harness's unit tests on the fixture, a failed `given` term and a failed `after` term each red.
4. **A premise in the story.** The fourth standing; a `when` objective and a `when` trigger over a stated condition; the play as an act and as a payer; `yields` as a supply; `DW1161`, `DW1163`, the widened `DW1156`, `DW1157`, `DW0204` and the completability messages. No world is read. Proof: a generated pair of documents per row of §4.3, red without the play and green with it (for Performable, red without the play's `yields`: the play stays, since the step after it waits on its condition); a debt whose only play's `given` is shut is `DW0204` naming the term; a play nothing awaits is `DW1161`.
5. **The record of the pinned inputs.** The packet table in `docs/reference/authored-content.md` and the test that holds it to the pinned list in both directions; the test that holds the alphabet's thirteen kinds to the table's "in the alphabet as" column. Proof: the counts printed, 66 classed of 66; a packet removed from the table is red; a kind the table names nowhere is red.
6. **A play proven and exported.** A play's legs in the route proofs, mounted legs included; the stance and the click of each act by round 2's function, `DW1162`, the window; the supply of each item; the premise hash; `validation/plays.json`, the `premises:` line and the rest of the binding; `Step::Play` and format 21. Proof: each of the three proofs red on its own perturbation (a wall across a leg, a box in front of a target, an item nothing supplies) and green on the repair; the hash moves on each of the four members of §7 and on nothing else, each perturbation named; the exported step read by round 3's parser.
7. **The gallery and the pages.** The units bound, the twenty-four probes, the reference pages, the skill pages, the demo-level row, the ADR's corrected lines re-read against what was built. Proof: `check-gallery-coverage.py`, `check-dw-codes.py`, `check-diagnostic-messages.py`, `check-skill-page.py` and `check-reference-versions.py` green; the gallery's two binding lines in the commit body.
8. **Closing.** On the assembled branch, before the pull request opens: the whole test suite with `--no-fail-fast`; the gallery ladder (the baseline regenerated once, every row attributed; coverage; PackTest); both bot ladders, the gallery bot and the gallery party bot, each run report stating its plays granted; the view jobs. Proof: each green on one revision, named; acceptance criteria 1 and 10 measured there and written into the closing commit body.

## Acceptance criteria

Checked against `4a58ec19f`: none holds there, and each is what implementation owes. Each states what it binds to.

1. **No play, no change.** A campaign that declares no play builds, at the feature's head, a tree that differs from the same campaign built at `4a58ec19f` only by `validation/plays.json`, which states zero and holds no row; by the `stated` count, zero, in `validation/conditions.json`; and by what this spec changes in every build: the `dsl_version` each output echoes, the exported paths' format number, and the manifest's hashes of those files and its code list's five new codes. It prints `play binding:` with zeroes and `premises: 0 stated`. Binds to every campaign among the engine's fixtures (`crates/dsl/fixtures/valid/*`, `crates/delvec/tests/fixtures/*`) whose documents differ between the two revisions by `dsl_version` alone, the count printed beside the fixtures excluded and why; a recorded measurement.
2. **The schema.** `delvec schema --stage all` exports `plays[]` with exactly the fields of §1, a step of exactly the thirteen kinds of §2.1 with the fields each takes, and `given` among the gate sites; `gate_consumers.rs` asserts 13 declaring schemas and 11 consumer classes, finds `Play` among the `Guard`'s holders, and prints the counts. Binds to thirteen kinds and one consumer class.
3. **A step is one input.** Each arm of `DW1159` and of `DW1160` in §11 is raised at `/content/plays/<i>` or `/content/plays/<i>/steps/<j>` and is silent on the repaired document. Binds to four arms of `DW1159` and nine of `DW1160`, each named in the test.
4. **The inputs are the game's.** The packet table's test prints 66 packets classed of 66 enumerated from the pinned `protocol.json`; every kind of the alphabet but `wait` appears in the table; a packet deleted from the table, and a kind deleted from it, are each red.
5. **A stated condition is leaned on, and only there.** With a play that names an opaque condition: a `when` objective on it validates where it was `DW1157`; a `when` trigger on it has the standing `act` in `validation/conditions.json`; an objective whose gate requires it is still `DW1157`; a flag only that trigger sets is held where a path performs the trigger and `DW0203` where none can. A `then` over a story-only and over a derived condition is `DW1163`. Binds to the gallery's stated conditions, their count printed and not zero, and to one generated document per arm.
6. **A play is proven where it is performed.** In the gallery every play is performed by at least one path, and `validation/plays.json` lists each performance with a stance and a target per step. A wall laid across a leg is the route family's code naming the play and the step; a body moved so that an NPC's dialogue box stands in front of the target is `DW1162` naming the box; a `with` nothing supplies is `DW0204` naming the step and the item; a `given` whose flag the path sets after the step is `DW0204` naming the term. Binds to every performance the gallery's paths make, the count printed with the count of plays, neither zero.
7. **The window belongs to the box.** A gallery actor that wears an answer box takes a play's `use-body` with a held item through the window `owed_uses` opens, performed while the gathered `collect` that opens it is open; the same use with an empty hand, and the same use performed where no such collect is open, are each `DW1162`. The gathered `collect` the window was built for is unchanged: its PackTest and its exported `use` are byte-identical.
8. **The premise.** `validation/plays.json` holds, per play, a 64-digit hash; building twice gives the same hashes; each of four perturbations — a word of the play, a clause of its condition, a byte of a content file, a block under its first stance — moves the hash of the play it touches, and a perturbation of a flag no play reads moves none. A `yields` the table reads is counted under `read` and changing its item to one the table does not hold moves it to `stated`. Binds to the gallery's plays, the count of premises printed and equal to the count of plays.
9. **Staging refuses.** `staging-gate.py` on a build holding one premise exits 1 with a reason naming the play and its hash, with a run report that is green; exits 0 under `--stage-anyway`, printing one `OVERRODE` line for the premise and writing `proven.premises` with `untried: 1`; exits as it does today on a build whose `validation/plays.json` states zero; refuses a build of this code set with no `validation/plays.json`. `check-gallery-stageable.py` is green on the gallery, which holds premises, because `--coverage-only` does not ask. Binds to four runs of the gate's tests and the gallery's points, the count printed.
10. **The path, and the bot.** The gallery's exported critical path holds a `play` step with every field of §9 in front of the `when` step it is for. The gallery bot passes with the play granted: the run report lists it under `granted` with its premise hash, states `performed: 0`, and the `when` objective after it is complete. A `given` term made false on the server fails the step. A format-20 path, and a step whose `do` the harness does not know, are refused. Binds to the gallery's play steps on its exported paths, the count printed and not zero.
11. **The gallery and the pages.** The units of §13 are bound in the gallery primary; the twenty-four probes are refused with their codes; the pages state what §13 lists; `check-dw-codes.py`, `check-diagnostic-messages.py`, `check-gallery-coverage.py`, `check-skill-page.py` and `check-reference-versions.py` are green.
12. **The debts are paid or stand named.** `docs/reference/authored-content.md` holds, for U1, U2 and U3, the read site or the run that settled each; a reading that disagrees with §2.2 is entered as read and the rule that rested on it is changed in the same round.

## Measurements this spec states

Written into the commit bodies that land the implementation: the packet count re-measured by the test; the count of gate sites; the gallery's `play binding:` and `premises:` lines; the count of presses round 2's function agrees with the existing proofs on; the count of fixtures criterion 1 binds to.
