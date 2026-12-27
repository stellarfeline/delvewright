# spec-0153: A party that falls is an act, and a body states its size — a trigger fires when the whole party has fallen and come back, a fighting body carries its scale and its footing as attributes every proof reads, an NPC may wear no name plate, and a body that can sit takes the pose

- **Status**: Proposed
- **Ground**: written against `feature/replay-endings` at `723dac56c` (`delvec 1.19.2`, `dsl 0.94.0`, `critical-path.json` format 23), read for: `TriggerOn`, `needs_anchor`, `attributes_its_actor`, the anchor rule (`DW0194`), `press_answer_checks` (`DW0427`) and the inert-field rule (`DW1052`) in `crates/dsl/src/trigger.rs`; the party-wipe detector `party_wipe_tick`, `cp_respawn_fire`, `cp_reset_<i>` and `party_reseat` in `crates/delvec/src/compiler/emit/checkpoint.rs`, and `WIPE`, `WIPED`, `wipes` in `emit/respawn.rs`; the death drive of `emit/packtest/checkpoint.rs`; the story worlds, acts, losses and debts of `compiler::flow` (`docs/reference/delvec/compiler/flow.md`), the ending reading of `compiler::ending` (`ending.md`) and the branch plan (`branch.md`); `Perform::verb("trigger", …)` in `compiler/plan/path/perform.rs` and `mock.rs`; `harness/src/critical-path.ts`, `sequencer.ts` (`assertEndgameNotReached`), `death.ts`; `MobAttributes` in `crates/dsl/src/wave.rs` and its one renderer `emit::equipment::attribute_entries`; `Footprint`, `entity_dims` and `entity_footprint` in `compiler/nav/world/body.rs` with their callers (`nav/counted.rs`, `nav/actor.rs`, `nav/furniture.rs`, `nav/vehicle.rs`, `nav/lethal.rs`, `lethal.rs`, `sculk.rs`, `strand.rs`, `emit/routes.rs`); `BodyPose` and `DW1101` in `crates/dsl/src/moves.rs` and `Verb::Resize` in `emit/moves.rs`; the NPC summon in `emit/npc.rs` (`CustomNameVisible:1b`); `docs/reference/authored-content.md` (what a campaign's own content may make and write), `multiplayer-semantics.md`, `npc-moves.md`.
- **What it is for**: a night a party can lose and take again. A story that ends badly when everyone falls, sends the party back to its last fire and lets it try for another ending needs the fall itself to be something the story can answer and the machine can perform. The same story has one body far larger than a person that a blade must not push about, an animal the party talks to that nothing may point at, and that animal sitting. None of the four belongs to that story: each is a mechanism any campaign configures.
- **Numbers**: spec `0153`. `dsl_version` `0.95.0` (the schema gains units), `critical-path.json` format `24` (the `wipe` step, §2.5, the `once` of a `when` step's oracle and the path's `harness_tag`, §12) and **no new DW code**: every refusal below lands on a rule the tree already has (§6).
- **Non-goals**: an ending that is not the end of the run (§7 says why none is needed); a body that walks to a place the story names; a dialog the story opens by itself; any campaign's story.

## 1. Four parts, two of them independent

| part | what | size | touches |
|---|---|---|---|
| **A** | `triggers[].on: wipe` (§2) | medium | `crates/dsl/src/trigger.rs`; `crates/delvec/src/compiler/emit/{trigger,checkpoint,respawn}.rs`, `emit/packtest/trigger.rs`; `compiler/{flow.rs,flow/story.rs,promise.rs}`, `compiler/plan/path/{perform,triggers,mock}.rs`, `compiler/nav/checkpoint.rs`; `harness/src/{critical-path,sequencer,executor,death}.ts`; `crates/delvec/tests/it/wipe_trigger.rs` (new) |
| **B** | `attributes.scale`, `attributes.knockback_resistance` (§3) | medium | `crates/dsl/src/wave.rs`; `emit/equipment.rs`; `compiler/nav/world/body.rs` and every caller of `entity_footprint` / `entity_dims` that is handed a wave mob or an actor; the muster probe (`emit/packtest/wave.rs`, `harness/src/wave.ts`); `crates/delvec/tests/it/body_size.rs` (new) |
| **C** | `npcs[].name_plate` (§4) | small | `crates/dsl/src/npc.rs`; `emit/npc.rs`; a test beside `v06_spawn_npc.rs` |
| **D** | `pose: sitting` (§5) | small | `crates/dsl/src/moves.rs`; `emit/moves.rs`; one pinned table and its dumper under `tools/maintenance/`; `docs/reference/npc-moves.md`; `crates/delvec/tests/it/body_moves.rs` |

**A is independent of B, C and D** and is built beside them. B, C and D all act on the body classes and go to one hand, in that order. Shared by every part, and therefore written once when the parts are assembled on the feature branch: the `dsl_version` step, `docs/reference/compiler.md`, `tools/ci/party-semantics.json`, the gallery documents (§8) and the gallery baseline.

## 2. Part A — a trigger that fires when the party has fallen **[authored, on cited facts]**

### 2.1 What the tree has

**[cited]** (`emit/checkpoint.rs`, `party_wipe_tick`): a campaign with a `bonfire` or a `respawn_wait` already detects a wipe. Each tick it counts the players alive by the death edge's own predicate; when none is alive and a player is present it latches `#wipe dw.sys` and tags every player `dw_wiped`. The first respawn spends the latch (`cp_respawn_fire`) and each body spends its own tag as it respawns; a bonfire's re-seat and `on_rest` run from that respawn. **[cited]** (`on_death[]`, `on_respawn`, `on_rest`): every root that answers a death is a reaction bundle. The flow model reads a reaction bundle as firing at a moment nothing names: an ending counts none among its writers, a datum one writes is undatable, `on_death` is credited as no flag producer, and no path performs one. **[cited]** (`TriggerOn`): no trigger watches a death. So a campaign can dress a wipe, and cannot make it a step of a story: an ending the party reaches by falling is reached by no story world (`DW1030`).

### 2.2 The surface

`triggers[].on` gains one arm: `{"on": "wipe"}`. It takes no field. It **fires when the whole party has fallen and come back**: on the first tick on which a wipe has been latched, a player is present, and no player present still carries the wipe's tag — every member who was down at the wipe has respawned or has left the server. It fires once per wipe. Alone, every death is a wipe.

It is a trigger in every other respect. `once` (with `once: false` it fires at every wipe), the trigger's gate (`requires_flags`, `forbids_flags`, `requires_state`, `requires_conditions`), `effects`, `clues` and `happening` on its effects are the ones every trigger carries. A gate that is shut on the firing tick spends that wipe: nothing is owed later. Several `wipe` triggers each fire on their own gate.

It names nobody and watches no place, as a `when` over a `party` condition does: its bundle runs with the party as its audience and no acting player.

### 2.3 Emission

- `wipes(plan)` answers true for a campaign that declares a `wipe` trigger, so the detector is emitted for it with or without a bonfire.
- Beside `#wipe`, the detector latches a second score that the first respawn does not spend (the returning latch). The root `tick`, after the respawn edge, runs every armed `wipe` trigger's `trig_<id>` when the returning latch is set, `@a` is not empty and no `@a[tag=dw_wiped]` remains, then clears the latch. Because it runs after the edge, the bonfire's re-seat and each returning member's `on_rest` have already run: the bundle reads the restored scene.
- `trig_<id>` is the function every trigger has: the anchored marker `[dw:complete <campaign> trigger/<id>]` first, then the gate, then the bundle.
- A campaign with no `wipe` trigger is byte-identical.

**Why it waits for the return.** **[authored; the vanilla half is unestablished and is established while this part is built]** A bundle fired at the moment of the wipe would address bodies on their death screens: a `teleport`, a `cutscene`, a `give-effect` would each act on a body that is about to be replaced by its respawn. Firing once every fallen member is back makes every verb mean what it means anywhere else. A member who stays on the death screen holds the trigger, as they hold their own return; a member who disconnects is not waited for and is put where the party is when they come back, by the rule that already seats a returning member.

### 2.4 The story model

A `wipe` trigger is **an act the party performs**, never a reaction:

- It is an elective ambient act, as every trigger a player fires is. It is never forced, and **the all world does not perform it**, as it performs no loss: a campaign's critical path never walks through a wipe.
- **Every `wipe` trigger is a world**: one witness per trigger per dialogue selection, the all world with that wipe performed, listed with the expiry and failure witnesses. It is also a candidate participation wherever a final scene reads what it writes, so an ending only a fall reaches has a world (`DW1030`'s question), and a declared branch that pins a flag it sets is searched through it.
- It is performed as an entry deed: once, in front of the first step in front of which its own gate holds. Its flags are credited from there and a datum it writes is dated there, by the one rule every placed deed takes (`Flow::deed_credit`).
- **Performing it moves the party.** After the deed the party stands on the seat of the checkpoint active at that step — the last `set-checkpoint` or rested `bonfire` the path performed — or at the delve's entry when none is. The leg to the next step is routed from that seat. A seat the next step cannot be reached from is the refusal the route already raises (`DW0311`), and the checkpoint's own no-stranding proof (`DW0315`) is unchanged.
- A campaign that declares a `wipe` trigger exports its worlds, as one with a limit or a failure act does.

### 2.5 The path, and the bot

`critical-path.json` takes one format step. A story world that performs a wipe carries, where the deed stands, a step of kind **`wipe`**: `{trigger, seat}` — the trigger's id and the cell the party comes back on. The harness performs it for real: it kills every bot of the run by command through the shared rejection rule, lets each respawn, asserts each stands on `seat`, and passes on the trigger's anchored marker. A death inside a `wipe` step is the step, never the run's failure; the death-loop, crash and full-health holds stand aside for it and for nothing else. An older bot refuses the kind.

The endgame rule is unchanged: a `wipe` step is not an objective step, and the campaign's marker still belongs to the last objective step.

### 2.6 The witness

Per declared `wipe` trigger the build generates the PackTest `wipe_<trigger>`. It drives the detector the way the checkpoint suite drives a death (the dummy read as down, then as respawned), and asserts in order: with the dummy down the trigger has not fired; on the tick after its return the marker's score is set and the bundle's first observable effect holds; a second tick fires nothing; with the trigger's gate broken a wipe fires nothing and leaves no latch. A campaign that declares a `wipe` trigger and no bonfire has the same four assertions.

## 3. Part B — a body's size and footing are attributes **[authored, on cited facts]**

### 3.1 What the tree has

**[cited]** (`wave.rs`, `MobAttributes`): a wave mob, an actor and a mount declare `attributes` in one shared type with four fields — `max_health`, `attack_damage`, `movement_speed`, `follow_range` — rendered by one function onto every body that carries them, the unleashed twin included. **[cited]** (`moves.rs`, spec-0136 §3.5 and §9): a body's size can be written only by the `resize` effect, on a staged body, kept until the next `resize`; a wave's mob takes no move, a re-seated or re-stood body comes back at its kind's size, and no proof reads the size a `resize` gave. **[cited]** (`nav/world/body.rs`): every proof that asks where a body fits — a spawn cell, a census seat, an actor's route, a lethal volume, a trap's reach — asks `entity_footprint(entity)`, the kind's size alone. **[cited]** (the actors row of `compiler.md`): `knockback_resistance` is written only by the compiler, on a `vulnerable` puppet, and the twin never inherits it.

So a fight's one large body can be made large only by an effect the story must remember to fire again after every return, its size is invisible to the proofs, and nothing a creator writes keeps a blow from pushing it.

### 3.2 The surface

`MobAttributes` gains two optional fields, on every class that carries the type:

- **`scale`**: the game's `minecraft:scale` base value, 0.0625–16 (the bound `resize` has; outside it the game clamps, so the value is refused at parse, `DW0100`).
- **`knockback_resistance`**: the game's `minecraft:knockback_resistance` base value, 0–1 (`DW0100` outside).

Both ride every body the type rides, by `attribute_entries`: a wave's spawn and its re-seat, an actor's puppet and its twin, a mount. On a `vulnerable` actor the puppet keeps the compiler's own `knockback_resistance` of 1 and the declared value rides the twin. Absent, the summon is byte-identical.

### 3.3 The size is read

**One function answers how large a body is.** `entity_dims` and `entity_footprint` take the body's declared `scale` (1 where none is declared) and multiply the kind's width and height by it before the footprint is cut; every caller that holds a wave mob, an actor or a mount passes that body's attributes, and a caller that holds only a kind passes none. No caller multiplies for itself.

**Each body of a wave is seated where the whole of it stands.** A stack larger than a walker — by its kind, its mount or its `scale` — takes the first cells that hold every column and cell it fills, and takes them before the smaller stacks choose, so a wave whose bodies differ in size seats them in another order than its document lists them. A wave of walkers is seated as it was.

What follows with no new rule: a wave's spawn cells and an aggro-edge ring are standable at the scaled footprint (`DW0312`, `DW0387`); a census box is reached at it (`DW1089`); an actor's `move-actor` route is walked at it; a wave's `lane` is walked at it, every distinct body of the squad over every leg (`DW0386`), where one route at a player's footprint stood for them all; a lethal volume, a trap and an answer box meet the scaled hitbox. A body declared too large for where it is seated is refused where a body too large by kind is refused today.

`resize` stays what spec-0136 made it: a move, kept until the next, unjudged. A body whose size is its own carries `scale`; a body that grows on a beat is resized.

### 3.4 The muster

The muster probe states every declared attribute of every wave body as the server reads it. It states the two new ones the same way, and the plan's `muster` block names them in the same order, so the bot refuses a wave whose bodies do not carry the size and footing declared.

## 4. Part C — an NPC that wears no name plate **[authored, on cited facts]**

**[cited]** (`emit/npc.rs`): every NPC is summoned with its `name` as `CustomName` and `CustomNameVisible:1b`, so the name floats over the body at every distance. An NPC's `name` is required: it titles its dialog and is inventoried for translation. So a body the party may talk to cannot stand unmarked among bodies that say nothing.

`npcs[].name_plate` is `"shown"` (absent) or `"hidden"`. Hidden, the summon carries neither `CustomName` nor `CustomNameVisible`: nothing is drawn over the body, aimed at or not. The name still titles the dialog and still translates; the engine addresses the body by its tag, never by its name, so nothing else moves. `deferred` and re-summoned bodies carry the same choice. Absent, the summon is byte-identical.

It is one field on one class because the NPC is the one class whose name is owed for something other than the plate: an actor, a wave mob and a vehicle that want no plate declare no `name`.

## 5. Part D — a body that sits **[authored; the vanilla facts are established while this part is built]**

**[cited]** (`moves.rs`, `npc-moves.md` §2): `pose` takes the five poses a mannequin keeps, and any body that does not ship as a mannequin is `DW1101`. The game accepts `sitting` as a mannequin pose name and silently stands the body.

`BodyPose` gains **`sitting`**. It is admitted on a body whose kind keeps a seat in its own save data, and on no mannequin:

- **The kinds are a pinned table**, read from the pinned jar by a dumper under `tools/maintenance/` as the variant and steering tables are: every entity type whose save data holds the boolean that seats it. Recalled, to be confirmed by the dumper and not relied on here: the tamable animals (`cat`, `wolf`, `parrot`) and `fox`.
- **Emission**: `data merge entity <body> {Sitting:1b}`; `pose: standing` on such a body writes `{Sitting:0b}`. Kept until the next `pose`, as every pose is.
- **Refusals**, all `DW1101` (a move its body cannot make): `sitting` on a body whose kind is not in the table, a mannequin included; any pose but `sitting` and `standing` on a body that is no mannequin.
- **Established once, on the pinned server, and recorded in `docs/reference/npc-moves.md`**: that a body summoned as the engine summons an NPC (`NoAI`, `NoGravity`) is drawn seated to a client after the merge and stays so across a save and a reload; and the save-data key per kind.

## 6. The rules

No code is added. Reused, each with the new shape named in its message:

| code | shape |
|---|---|
| `DW0427` | a `wipe` trigger with `audience: presser`: a wipe names nobody |
| `DW0194` | a `wipe` trigger with `at`: it watches no cell, as a `when` watches none (`needs_anchor`) |
| `DW1052` | a `wipe` trigger with `prop`, `highlight`, `release` or `answers`: it is no press, so the field binds to nothing |
| `DW0503` | `audience: actor` on an effect in a `wipe` bundle |
| `DW0311` | the step after a performed wipe cannot be reached from the seat the party comes back on |
| `DW1030` | unchanged in what it asks; a `wipe` trigger is now a writer a world can perform |
| `DW0100` | `scale` or `knockback_resistance` outside its bound; an unknown `name_plate` value |
| `DW0312`, `DW0387`, `DW1089`, `DW0386` | a scaled body that does not fit its spawn cells, its ring, its census box or a leg of its lane |
| `DW1101` | `sitting` on a body that cannot sit; a mannequin pose on a body that is none |

## 7. What it leaves out, by name

- **An ending that is not the end of the run.** A story that shows a bad ending and sends the party back needs none: the ending's scene is an act that writes which ending was reached, the return is the scene's own last beat, and `campaign-complete` — gated on that datum — fires on the one act by which the party stops. Every ending is then a named `campaign-complete` a story world reaches, the ending proofs, the ending PackTests and the bot read it as they read any ending, and the marker arrives once, at the last objective step. What made a fall unreachable was the fall, which Part A makes an act.
- **A loose body that walks where the story points.** The pinned game gives no command that sends a body with its own AI to a place: a target is data-settable for the warden alone (`compiler.md`, the `unleash-actor` row). A decoy body nobody can see is a lower-layer hack and is excluded.
- **A blow that throws a body back.** Every damage type the `damage` effect offers is in the game's `no_knockback` tag; a campaign tosses and slows.
- **A `kill` objective over an actor**, so that an actor's death carries the main path. A body the main path must fell is a wave.
- **A dialog the story opens**, a speaker other than the NPC, and a count of conversations per player: a choice is a prop the party presses or an option on a body the party clicks, and a conversation's progress is the party's flags read by the cast ledger.
- **An effect box centred on the acting player.**
- **A route proof for a body's own AI.** A scaled body is proven to fit where it is seated and counted; whether it finds its way down a street is the designer's and the playtest's.
- **`scale` read by `resize`'s own sweep**, and a plate drawn only when aimed at.

## 8. The gallery, the harness and the pages **[authored, under spec-0039]**

The gallery binds every unit the schema gains, each moving an emitted byte when its declaration is perturbed: a `wipe` trigger beside the gallery's bonfire, whose bundle writes a datum a gallery ending reads and tells the party, so the gallery's `endings.json` lists a world that performs it; `scale` and `knockback_resistance` on one mob of `wave/muster`; `name_plate: "hidden"` on `npc/groom`; a `pose: sitting` on `npc/groom` in a bundle the gallery's path fires. Probes, each refused with its code: a `wipe` trigger with `audience: presser` (`DW0427`), one with a `prop` (`DW1052`), a `scale` of 20 (`DW0100`), a wave mob scaled past its spawn cell (`DW0312`), `sitting` on a villager (`DW1101`).

The gallery's second play scoops a body no objective needs, so a story world may perform it before or after the objective beside it.

The gallery's PackTest suite carries `wipe_<trigger>`; the gallery bot walks the wipe witness's path and performs the `wipe` step; the gallery party run performs it with every member down.

Pages: `compiler.md` (the trigger row, the stage-5 `waves[]` and `actors[]` rows, the stage-2 row, the `pose` row, the emission rows, the completion-marker and path-format sections, the spec cross-reference), `delvec/compiler/flow.md` (the wipe witness beside *Losses*), `delvec/compiler/branch.md` and `ending.md` (a wipe as a writer), `multiplayer-semantics.md` (one row: a wipe is the party's, and waits for every member down), `npc-moves.md` (the seat), `body-variants.md` or `npc-moves.md` (the plate), `tools/ci/party-semantics.json` (a row per new unit), and the `/new-delve` page `references/quest-capabilities.md` (*When the party falls*, *A body's size*).

## 9. Layers

| check | judges | layer |
|---|---|---|
| what a command does to a body on its death screen; that `knockback_resistance` 1 leaves a struck body in place; that a mob's hitbox and its pathing take `scale`; that a seated `NoAI` body is drawn seated; that a body with no `CustomName` draws nothing | vanilla behaviour | established once on the pinned server while each part is built, recorded with its read site in `docs/reference/` |
| the detector, the returning latch, the firing order, the marker; the two attribute lines on every body; the footprint at a scale; the plate; the seat's merge | the compiler's output | `wipe_trigger.rs`, `body_size.rs`, `body_moves.rs`, the NPC test |
| the wipe witness, its deed, its seat and its `wipe` step; an ending a fall reaches | the compiler's output | `wipe_trigger.rs` over `endings.json`, `branch-plan.json` and the world path |
| a declared wipe trigger fires on the running server, once, after the return | a campaign's content | the generated `wipe_<trigger>` |
| a path through a wipe is walked | a campaign's content | the bot's `wipe` step |

## 10. Acceptance criteria

1. **Surfaces.** `delvec schema --stage all` exports `TriggerOn`'s `wipe` arm, `MobAttributes.scale` and `.knockback_resistance` with their bounds, `npcs[].name_plate` and `BodyPose`'s `sitting` at the stepped `dsl_version`; every document the repository holds parses.
2. **The wipe fires on the return.** `wipe_trigger.rs::a_wipe_trigger_fires_once_every_fallen_member_is_back`: the detector is emitted with no bonfire; the returning latch is set on the line that latches `#wipe` and is not cleared by `cp_respawn_fire`; `tick` calls `trig_<id>` after the respawn edge, under the latch, `if entity @a` and `unless entity @a[tag=dw_wiped]`, and clears the latch on the next line. `a_campaign_without_a_wipe_trigger_is_byte_identical`: the fixture's datapack is the pinned one, which differs from the build before this spec in the address of the harness's lines (§12.1) and the muster's two new readings (§3), and in nothing a wipe emits.
3. **The wipe is an act.** `a_wipe_is_a_world_and_never_the_critical_path`: the fixture's critical path holds no `wipe` step; `branch-plan.json` holds one witness per `wipe` trigger whose `entry_deeds` names it; an ending gated on a datum only the wipe's bundle writes is listed in `endings.json` with that world, and — the perturbation — with the trigger removed the same ending is `DW1030`.
4. **The party comes back on the seat.** `a_performed_wipe_stands_the_party_on_the_active_checkpoint`: the witness's `wipe` step carries the seat of the last checkpoint its path performed, and the entry cell where it performed none; the next step's leg starts there; with that seat walled off from the next step the build is `DW0311`.
5. **The bot.** The harness unit tests: a `wipe` step kills every bot, asserts each on `seat` and passes on the marker; a death outside a `wipe` step still fails the run; a bot at the previous format refuses the artifact. The gallery bot walks the wipe witness green, and reds when the build's `trig_<id>` call is removed from `tick`.
6. **The witness.** `every_declared_wipe_trigger_has_its_running_server_witness`: one `wipe_<trigger>` per trigger with the four assertions of §2.6 in order; the gallery's PackTest suite runs it green on the pinned server.
7. **Refusals of a wipe.** `dw0427_a_wipe_names_nobody`, `dw0194_a_wipe_watches_no_cell`, `dw1052_a_wipe_is_no_press`, `dw0503_no_actor_in_a_wipe_bundle`, each with the same trigger passing without the field.
8. **Size and footing ride every body.** `body_size.rs::the_two_attributes_ride_every_body_the_type_rides`: the wave's spawn, its re-seat, an actor's puppet and its twin and a mount each carry the two entries; a `vulnerable` puppet carries the compiler's 1 and its twin the declared value; absent, each summon is byte-identical.
9. **The size is read.** `a_scaled_body_is_judged_at_its_scale`: a zombie at `scale` 3 has a footprint of nine columns and six cells of height; seated in a cell with a two-block ceiling it is `DW0312`, and builds at `scale` 1; a census box only a one-column body reaches is `DW1089` at `scale` 3. `one_function_answers_a_bodys_size`: an agreement test asks every footprint consumer the same generated bodies and reds on any difference.
10. **The muster.** The muster line and the plan's `muster` block name the two attributes; the gallery bot refuses a build whose spawn drops the `scale` entry.
11. **The plate.** `a_hidden_name_plate_summons_no_name`: the summon of a hidden NPC, at load and by `spawn-npc`, holds no `CustomName`; its dialog title and its l10n key are unchanged; absent, byte-identical.
12. **The seat.** `body_moves.rs::a_body_that_can_sit_takes_the_pose`: the merge line for `sitting` and for `standing` on a cat; `dw1101_a_body_that_cannot_sit` (a villager, a mannequin) and `dw1101_a_mannequin_pose_on_an_animal`; the table's kinds equal the dumper's output for the pinned jar. `docs/reference/npc-moves.md` states the server run.
13. **The gallery.** `check-gallery-coverage.py` reports 0 in neither state with the units of §8 bound; every probe of §8 is refused with its code; the gallery analyzes and builds.
14. **Codes and pages.** `check-dw-codes.py`, `check-diagnostic-messages.py`, `check-capability-ownership.py`, `check-effect-roots.py`, `check-party-semantics.py`, `check-skill-page.py` and `version_sites.py verify` are green.
15. **The harness's lines are the harness's** (§12.1). Every build the test helper proves is read: each line holding `[dw:` is told to `@a[tag=dw_harness]`, no line puts the tag on a player, and the completion, expiry, census, actor and muster tokens are each found. `harness/test/enrolment.test.ts` and `placement.test.ts`: the walking bot is enrolled before the placement wait, a late member by the walking bot's hand; a bot that does not hear the line fails by its name.
16. **A `once` trigger's earlier marker passes its `when` step** (§12.2), and one that re-fires owes a fresh marker: `harness/test/performance.test.ts`, both; `critical-path.test.ts` refuses `once` on any other verb.
17. **A talk beat is judged where its own gate is open** (§12.3): `dw0858_a_row_after_the_objectives_own_forbidden_flag_hides_nothing`, `dw0858_a_line_shown_only_after_the_forbidden_flag_is_refused`, `dw0858_a_row_before_the_objectives_own_required_flag_hides_nothing`.
18. **A lane is walked at each body's size**: `a_lane_leg_is_walked_at_the_bodys_own_size`, a vindicator three cells tall stopped by a ceiling the same body at its kind's size marches under.
19. **A withheld shriek is no surprise** (§12.4): `harness/test/sculk.test.ts`, a shriek at a cell a leg withholds passes and one at a cell no leg names fails.

## 11. Measurements this spec states

Written into the commit bodies that land the implementation: each server run of §9's first row with its instrument and the pinned jar's hash; the gallery's coverage line before and after; the ticks between the last respawn and the trigger's marker, read on the server.

## 12. Four faults the parts met, closed with them **[authored]**

A path that walks through a fall performs acts in an order no path performed them in before, and a story that turns on hidden deeds must not print them. Each fault below stood between the parts above and a walk of them.

### 12.1 The harness's lines reach only the harness

Every line the bot reads from chat — completion and expiry markers, a wave's and an actor's census, the muster — was told to every player, so a player's chat printed each objective as it completed, hidden ones included. One function, `plan::tell_harness`, now writes them all, to the players who wear one tag. The path names the tag (`harness_tag`), and nothing the datapack emits sets it: a play with no harness prints none.

The harness enrols each bot as it joins: the walking bot on its spawn, before it waits for the world to be placed, so no marker is spoken before it can hear one; every other member by the walking bot's hand, at every join. A bot is enrolled once its own client has heard a line spoken to the tag, and one that does not hear it fails the run by its name. Lines written for players stay told to every player, and no judge reads one.

### 12.2 A trigger that fires once is heard once

A `when` trigger's condition may come true anywhere on a path. Where it fires once in a world and came true before the step that waits on it, no second marker ever comes. The path states `once` on that step's `fired` oracle, and a marker the run has already heard passes it. **This asserts less**: the step no longer shows that the firing came after it began, only that the trigger fired in this run. A trigger that re-fires, and every trigger a step presses, still owes a marker of its own.

### 12.3 An objective's own gate is part of its being pending

`DW0858` judges a talk beat in every settled state in which it is pending, and read a `cast` row as hiding the body even where the objective's own `forbids_flags` had already closed it. The objective's gate is now read with its quest's: a flag it forbids is unset in every state judged, and a state that never sets a flag it requires is left out, counted.

### 12.4 A shrieker the compiler withheld is not a surprise

Where a loose body may click a sensor before the party does, the path names the shrieker beside it as withheld: it may answer the party or not. The harness read only the shriekers a leg owes, so a world in which every leg past a shrieker withholds it failed on any answer. The withheld cells are now read with the predicted ones when a shriek is judged unpredicted. **This asserts less**: a shriek at a withheld cell passes; one at any other cell still fails the run.
