# spec-0146: No signal changes a block — every block that reads a redstone signal, in every piece and every world the build writes, stands out of reach of every block that can originate one; a trap's dispenser is fired by a command and nothing joins it to its trigger; and the blocks a player's own input sets are read from the pinned jar

- **Status**: Proposed
- **Depends on**: ADR-0041 (Draft), whose fifth step this is: §4.5, §4.10 item 7, §7, §8 step 5 and the two open questions on a dispenser's act and on the gallery. It needs nothing of steps 1 to 4. The Forbidden-zones line for signals that ADR-0041's Consequences name is the constitution's to add; this spec is written to it.
- **Ground**: written against `main` at `32339a909`, read for: `compiler::gatesignal` (`shut_gates`, `prove`, `check`, its binding and ledger), `compiler::sculk` (`Write`, `runtime_writes`, `possible`, `neighbours`, `prove_reach`, `DW1000`), `crates/dsl/src/blockshape.rs` (`redstone_row`, `redstone_source`, `redstone_conductor`, `redstone_reader`, `is_hand_pressed`), `crates/dsl/data/redstone-1.21.11.tsv` and `tools/maintenance/dump-redstone.py`, `crates/dsl/src/trap.rs` (`Trap`, `TrapTrigger`, `TrapEffect`, `stepped_blocks`), `compiler/plan/trap.rs` (`TrapPlan`), `compiler/emit/trap.rs` (`trap_setup`, `trap_fire_tick`, `trap_fire_guard`, `trap_payload_fns`, `trap_fns`, `volley_fns`), `compiler/emit/packtest/trap.rs`, `compiler::trap_trigger` (`DW0917`), `compiler::claims` (`ClaimKey::AnchorDispenser`), `gallery/prefab-generator/src/main.rs`, `gallery/quests.json`, `crates/delvec/data/commands-1.21.11.json`, `docs/reference/compiler.md` (*No signal opens a shut gate*), `docs/reference/delvec/compiler/gatesignal.md`; and the pinned server jar (sha256 `f83b8e09…dd1726`) with its mappings (sha1 `5621e925…5955`), read with `javap -c -p`, for every statement §11 lists as read.
- **What it is for**: a lever that opens a door is a lever, a trigger and one effect, and the engine reads all three; a lever wired to a door is a second way to change the world that no proof sees. After this spec the second cannot be built, in a piece or in a world, and the one mechanism the engine itself still left to a wire, a trap's dispenser, is fired by a command.
- **Research**: no craft question is decided here. Every statement about the pinned game is **[read]** (with its read site: a class and method of the pinned jar, or a file the repository vendors) or **[unsupported]** (§11 lists each with the round that owes its reading). Every rule of the engine is **[authored]**.
- **Numbers**: spec `0146`; `DW1165` to `DW1167` used (§9); `DW1168` to `DW1170` returned unused. No `dsl_version` (§13).
- **Non-goals**: conditions, plays and trials (ADR-0041 steps 2 to 4); an authored write to the world and its frames, an entry as a readable atom, and the rest of the behaviour table (step 6); what a reader's state does when it is laid as if powered and no signal holds it there (the column ADR-0041's open questions give to step 6); any proof that a shot reaches a body; any change to a campaign in the content repository.

## 1. The rule **[authored, under ADR-0041 §4.5]**

Three things change a block in a delve: a command, a player's own input on that cell, and what a block does by itself with no signal. A redstone signal is not a fourth. The engine holds this by one refusal: **no cell that may hold a block that originates a signal may power a cell that may hold a block that reads one.** It is a rule about two blocks and the space between them. Nothing is refused by name: a lever with no reader in its reach is an entry, a redstone torch with none is a light, a dispenser with no source in reach is a block a command acts on, and a line of dust at rest is a marking on a floor.

The rule is asked without following a signal. Every block that can carry one — dust, a repeater, a comparator, a torch, a detector rail, a calibrated sensor — is itself a reader **[read: the seven rows of `redstone-1.21.11.tsv` that are both source and reader, and `repeater`, `comparator`, `redstone_wire` among them]**, so the first link of any circuit is an origin beside a reader, and that pair is refused. No range, no delay and no strength is modelled.

## 2. What a block is to a signal

Five facts, each measured per block from the pinned jar and held in `crates/dsl/data/redstone-1.21.11.tsv`. Three exist; two columns are new.

| Fact | Column | What it holds | Standing |
|---|---|---|---|
| **Source** | `signal_source` | `BlockState.isSignalSource()` on any state | exists **[read]**: 55 blocks |
| **Conductor** | `conductor` | `BlockState.isRedstoneConductor`, `always`, `never` or by the state's collision shape | exists **[read]** |
| **Reader** | `reads_signal` | a class of the block invokes a `SignalGetter` read | exists **[read]**: 114 blocks |
| **Relay** | `relay` | a source that emits only what it receives, and nothing at rest | new; rows below **[read]** |
| **Reads above** | `reads_above` | a reader that also asks whether the cell above it is powered | new; rows below **[read]** |

**An origin** is a source that can emit with no signal reaching it. Every source is an origin, in every state, except a relay at rest. The model never asks whether a lever is thrown, a plate stood on or a sensor listening: it reads every origin as on and strong toward every face, so it can only refuse more.

**A relay** is one of two blocks. `minecraft:redstone_wire` emits its `power` property and nothing when that is 0 **[read: `RedStoneWireBlock.getSignal` and `getDirectSignal`]**, and its power is set only from the signal reaching its cell and from wire beside it **[read: `DefaultRedstoneWireEvaluator.calculateTargetStrength`, `RedstoneWireEvaluator.getIncomingWireSignal`, `RedStoneWireBlock.getBlockSignal`]**. `minecraft:repeater` emits nothing unless `powered` **[read: `DiodeBlock.getSignal`]**, and turns on only when the signal behind it is above 0 **[read: `DiodeBlock.shouldTurnOn`, `getInputSignal`]**. **At rest** is `power=0` for wire and `powered=false` for a repeater; a bare id is its default state, which is at rest for both (`crates/dsl/data/block-defaults-1.21.11.json`). A relay in any other state is an origin. A comparator is not a relay: what stands behind it can turn it on with no signal (§12), so it is an origin in every state. Any source the table does not mark is an origin.

**Why a relay at rest is not an origin, and how the engine knows.** A relay is a reader. In a world the rule accepts, no origin reaches any reader, so none reaches a relay; a relay at rest is fed only by other relays at rest; so no relay ever leaves rest, and none ever emits. This is the one case in which a reader may stand beside a source: dust beside dust, dust beside a repeater, dust beside a door. The engine knows it from the `relay` column and the state in the cell, and from nothing about the room.

**Reads above.** `minecraft:dispenser` and `minecraft:dropper` fire when `hasNeighborSignal` holds at their own cell or at the cell above **[read: `DispenserBlock.neighborChanged`; `DropperBlock` extends `DispenserBlock` and does not override it]**. `minecraft:piston` and `minecraft:sticky_piston` extend on a signal from any of their own neighbours but the one they face, or from any neighbour of the cell above but the piston itself **[read: `PistonBaseBlock.getNeighborSignal`]**. Every other reader asks at its own cell: by `hasNeighborSignal(pos)` (skulls, bell, big dripleaf, the command blocks, copper bulb, crafter, fence gate, hopper, note block, redstone lamp, shelf, structure block, test block, TNT, trapdoor, the rails), by `getBestNeighborSignal(pos)` (wire), or by the signal one face neighbour sends toward it (a torch from the block it hangs on, a repeater and a comparator from behind and from their sides, a calibrated sensor from behind) **[read: the call sites of §11, R4]**. A door asks at its own cell and at its other half **[read: `DoorBlock.neighborChanged`]**, which is itself a door cell and is judged as one.

**How the two new columns are written and held.** They are readings, not measurements a reflection can make, so `tools/maintenance/dump-redstone.py` carries them as a declared list, each entry a class, a method and what was read there, and writes the columns from it. The dumper already finds every method of every block class that invokes a `SignalGetter` read; it refuses to write a table while one of those methods has no entry in the list, and it refuses while a source's class has no entry saying whether it is a relay. A pin that adds a reader or a source therefore cannot regenerate the table until that block is read. `--check` diffs the regenerated table against the committed one.

**An id the table does not hold is the most adverse block**: an origin, a conductor, a reader that reads above. `redstone_source`, `redstone_conductor` and `redstone_reader` answer `false` for such an id today; they change to `true`, and the two new readers answer `true` with them. The pinned registry admits no such id, so the change binds nothing in a build and is held by a test.

## 3. Reach **[the game's rule read; the model authored]**

**[read]** `SignalGetter.hasNeighborSignal(pos)` is true when `getSignal(pos.relative(d), d) > 0` for any of the six faces. `getSignal` is the neighbour's own weak signal toward the cell and, when the neighbour is a conductor, the greatest strong signal any of the neighbour's six neighbours sends into it. A conductor sends no signal of its own. The read sites are recorded in `docs/reference/compiler.md`, *No signal opens a shut gate*, and stand.

**[authored]** The reach of an origin at cell `s` is its six face neighbours, and the six face neighbours of each of those that may hold a conductor, `s` itself excluded. This is the model `gatesignal::prove` holds today, unchanged.

A reader at cell `r` is **in reach** of an origin at `s` when:

1. `r` is in the reach of `s`; or
2. the reader reads above and the cell above `r` is in the reach of `s`; or
3. both blocks are `minecraft:redstone_wire`, the one at `s` is not at rest, and `r` is one step sideways and one step up or down from `s` — the eight cells wire reads wire across with no signal between them **[read: `RedstoneWireEvaluator.getIncomingWireSignal` reads the `power` of wire at each horizontal neighbour, at the cell above a neighbour and at the cell below one]**. The model ignores the two conductor tests that method makes, so it can only refuse more.

Nothing else carries. An observer is a source and reads no signal; a sculk sensor is a source a vibration sets off; a rail line passes power only through powered rails **[read: `PoweredRailBlock.findPoweredRailSignal`, `isSameRailWithPower`]**, each of which is a reader judged at its own cell. Each is an origin beside which no reader may stand, and none needs a rule of its own.

## 4. What is asked, of what, and when

**The quantifier.** `DW1047` holds when, for every cell `r` and every block `r` may hold that reads a signal, and every cell `s` and every block `s` may hold that is an origin, the reader at `r` is not in reach of the origin at `s`. "May hold" is the engine's existing reading (`sculk::possible` over `sculk::runtime_writes` and the relight fixtures): the block as placed, and every block any runtime write, prop or fixture may lay there, all at once. That is every state the story can put the world in, and every order of its unforced writes besides, so one pass judges every world the build writes, the validation worlds of each story state among them.

**Where it is asked.** At a piece's door and at the build, by one function.

- **At each door a piece enters by** — `delvec prefab audit`, `delvec grammar expand` and `delvec sculpt`, and any other command of the `delvec` command line that writes or admits a prefab's `.nbt`, which the implementing round enumerates from the command-line type and lists — over the piece's own blocks, with no writes. A pair inside a piece is a pair in every world that seats it, so it is refused where it is entered, and a red writes no `.nbt`, as those doors' other obligations do. The doors are where a refusal arrives early; the build is the gate, and a piece an outside generator writes passes no door and is judged there.
- **At the build**, right after the world block where `DW1047` ran (`emit::routes::prove_world` returns to `emit_all`, which asks it), because a `collapse`'s debris is planned in that block: over the assembled world, which holds every seated piece, the terrain, the site plan's seams, `detail`, `sculpt` and the placed edit batches, and over every runtime write. The emitted-lines test below found writes "may hold" did not read, and the model reads them: the blocks a `collapse` leaves on its debris cells and the floor it paves (`nav::CollapseGeometry::laid`), and every block the world holds while it is built and not once it is (`assembled::Overwritten`) — an area's ground under a template, a template's block under a seal or a later template, a gate's block before the world-load clear, a falling block where it was placed before it settles, the block an edit batch applied at load replaces — each kept where the step that replaces it is decided.

The module is `compiler::signal` (renamed from `compiler::gatesignal`, whose question was a gate's). `signal::prove(blocks, writes)` is the one implementation, and every entry point calls it and nothing else.

**The model covers what the emitter lays.** A test parses every line of the emitted tree of every gallery point — the primary and every overlay — (`CommandTree::parse_line`), takes each whose write class is `space` (`crates/delvec/data/command-writes-1.21.11.tsv`), and asserts every block it lays in a cell is one `possible` returns for that cell. A line whose block or cells are not literal is listed by name with the reason it cannot lay a source or a reader. The count of lines, and of each exclusion, is printed.

**`DW1000` is retired into `DW1047`.** Its first arm, a reader in a sculk sensor's reach, is this rule for one kind of origin under a reach that is a subset of §3's. Its second arm, a source or a conductor in a calibrated sensor's input cell, is this rule too: a source there is an origin in a face neighbour of a reader, and a source beside a conductor there reaches the sensor through it. `sculk::prove_reach` and `DW1000` are deleted; the number is not reused.

**The refusal.** `DW1047` keeps its number, its tier (build) and its model, and judges the validity of a world. The message names the origin, its cell, how it comes to be there (as placed, or laid by which write) and, where the entry class has it (§6), which input of a player sets it; the reader, its cell and how it comes to be there; how the power gets from one to the other (a face neighbour, through which conductor, or through the cell above); how many pairs the world holds in all; and the remedy: move one of them out of reach, or keep both and have a command do what the signal was for — a trigger on the entry whose effect writes the exit. The first pair in cell order is the one named.

**The binding.** Every build that assembles a world, and every door, prints before the verdict, zeroes included: `DW1047 binding: R cell(s) that may hold a reader judged of R (A reading above, G in a shut gate, W laid by a write); S cell(s) that may hold a source examined — E a player's input sets, K relay(s) at rest and not origins, O other origin(s) (X laid by a write); P pair(s) in reach, the nearest origin D block(s) from a reader` — or `no origin to measure against`. The build writes `validation/signal.json` (replacing `validation/gate-signal.json`) with the same counts, every pair, and a row per source cell with its class. A world with no reader, or with no source, passes with its zeroes stated.

## 5. What stands and what is refused **[authored; each row is a test of §4]**

| World | Verdict |
|---|---|
| A lever on a wall, a door three cells away, a trigger on the lever whose effect opens the door | stands |
| A lever on the wall beside a door, or on the far side of the block beside it | `DW1047` |
| A pressure plate on the floor in front of a wooden door | `DW1047` |
| A plate on a fence post as a table, a trapdoor in a cell beside the plate | `DW1047`: a body on the table would flip the trapdoor |
| A redstone torch on a wall with no reader in reach | stands: a light |
| A line of dust at rest across a floor, a door beside it | stands: no origin reaches the dust |
| The same line with a lever, a torch or a redstone block beside any cell of it | `DW1047`: the origin reaches a reader, the dust |
| Dust laid with `power=15` beside dust at rest, or diagonally above it | `DW1047` |
| A dispenser in a wall and a plate on the floor, where neither the dispenser nor the cell above it is a neighbour of the plate or of a conductor beside the plate | stands |
| A dispenser with a lever on the block above it | `DW1047`, through the cell above |
| A piston, a TNT block, a redstone lamp, a note block, with no origin in reach | stands, and never acts |
| A comparator beside a chest, no reader in the comparator's reach | stands (§12) |
| A trapped chest sunk in a floor beside a shut seam's hatch | `DW1047`, as today |

## 6. The entry class **[the measure authored; its rows read by the dumper]**

An entry is a block whose own state a player's input sets. It is the second behaviour class of ADR-0041 §4.3, it is not a list, and it is independent of the signal facts: a tripwire string is an entry and no source; a redstone block is a source and no entry.

**The table.** `crates/dsl/data/block-behaviour-1.21.11.tsv`, one row per block id of the pinned registry, written by `tools/maintenance/dump-block-behaviour.py`, which shares the pin, fetch and mapping steps of `dump-collision-tops.py` as `dump-redstone.py` does. Step 6 adds the remaining behaviour classes to this table as columns; this spec writes one column.

**The column `set_by`** is the set of a player's inputs that may set a block of this id, drawn from four:

| Input (ADR-0041 §4.6) | The game's hook | 
|---|---|
| `use` — use a block | `BlockBehaviour.useWithoutItem`, `BlockBehaviour.useItemOn` |
| `touch` — go to a place | `BlockBehaviour.entityInside`, `Block.stepOn`, `Block.fallOn` |
| `strike` — strike a block | `BlockBehaviour.attack` |
| `shot` — use the held item, at range | `BlockBehaviour.onProjectileHit` |

A block has an input in its set when the hook, as its class or an ancestor below `BlockBehaviour` declares it, reaches a call that sets a block (`setBlock`, `setBlockAndUpdate`, `removeBlock` or `destroyBlock` on a receiver assignable to `LevelWriter`) through methods of the block's own classes: the class and its ancestors below `BlockBehaviour`, its block-entity class and ancestors below `BlockEntity`, and classes nested in any of them — the class set `dump-redstone.py` reads. Hooks and setters are resolved from the mappings by mapped name; no obfuscated name is written down. The hooks exist under those names in the pinned jar **[read: `LeverBlock.useWithoutItem`, `ButtonBlock.useWithoutItem` and `entityInside`, `BasePressurePlateBlock.entityInside`, `TripWireBlock.entityInside`, `TargetBlock.onProjectileHit`, `DoorBlock.useWithoutItem`]**.

**What the measure says and does not say.** It is a reading of what may happen, by class. A block with an empty set is one no input of a player sets by a path through its own classes. A block with an input in its set may be set by it; which property moves, to what, and whether one block of the class refuses the input — an iron door refuses a hand (`docs/reference/doors-by-hand.md`) — is the reading step 6 adds, row by row, before any proof rests an attainment on an entry. Nothing in this spec rests an attainment on `set_by`. A change of state made from a class outside the block's own is not seen; the direction of that miss is that a block is not called an entry, which refuses a use and proves nothing false.

**An unmeasured block** takes the most adverse class, all four inputs: nothing may rest on its state. The table is complete over the registry, so this binds no block; a test holds the row count equal to the pinned block registry's and prints both.

**What reads it in this step.** `signal::prove` classes each source cell it examines by it, for the binding line, the ledger and the refusal's wording (§4). And three agreement tests hold it to lists the tree already has, each made by another method: every block `blockshape::is_hand_pressed` names except `minecraft:bell` has `use` (a bell rings and sets no state, and its row says so); every block of `trap::stepped_blocks`, which a test holds equal to the game's `#pressure_plates` tag plus the tripwire string, has `touch`; `minecraft:target` has `shot`.

## 7. The trap verb fires its dispenser by command

**Today.** A trap's `effect: {dispense: {item, count}}` loads the dispenser its anchor's `dispenser` socket names (`trap_setup`: `item replace block … container.0 with <item> <count>`) and emits nothing else: the piece's own wiring carries the trigger's signal to the dispenser. A trap whose anchor names no socket emits no line for its effect and is not refused. The gallery's `trap/plate` is that case: `anchor/march` declares a `trigger_block` and no `dispenser`, so the effect it declares ships as nothing.

**The detector is the one the tree has.** `trap_fire_tick` already detects every trap that carries a command `payload`: for a plate or a tripwire, one line per tick testing whether a player's box meets the trigger cell, latched on `#trapfire_<id>`; for a trapped chest, the chest's own reported use. That detector is now emitted for every trap, and `trap_fire_<id>` exists for every trap: it sets the latch, performs the dispense act if the trap declares one, then runs the payload bundle if it has one. The gate (`#trapgate_<id>`), the disarm latch (`#trapdis_<id>`), `reset` and the hardware a gate removes are unchanged. It fires for a player and for nothing else, where a wire fired for any body or dropped item that pressed the plate.

**The act.** With `d` the socket cell, `f` the unit step of the dispenser's `facing` as the assembled world holds it at `d`, `c` the centre of `d`, and `m` = `c` + 0.7·`f` + (0, 0.1, 0):

```
# in trap_fire_<id>
execute unless items block <d> container.0 <item> run playsound minecraft:block.dispenser.fail block @a <c> 1.0 1.2
execute if items block <d> container.0 <item> run function <ns>:trap_dispense_<id>

# trap_dispense_<id>
item modify block <d> container.0 <ns>:trap_spend
summon <entity> <m> {Motion:[<1.1 f>],pickup:0b,crit:0b,item:{id:"<item>",count:1}}
playsound minecraft:block.dispenser.launch block @a <c> 1.0 1.2
```

`<ns>:trap_spend` is one emitted item modifier, `set_count` of −1 added. Numbers are written through `motion_component`, as a volley's are.

- **The ammunition is the dispenser's own contents.** `count` means what it meant: each firing spends one, and an empty dispenser clicks and fires nothing **[read: `DispenserBlock.dispenseFrom` posts level event 1001 and no behaviour when `getRandomSlot` is negative; `ProjectileDispenseBehavior.execute` shrinks the stack by one]**. A disarm keeps its one line (`data modify block <d> Items set value []`), and the guard above is what makes it stop the trap. A player who empties the dispenser by hand has disarmed it, as with a wire.
- **The shot is the game's, without its scatter.** The dispenser places a projectile at its centre plus 0.7 of its facing and 0.1 up **[read: `ProjectileItem$DispenseConfig$Builder`'s default position function is `DispenserBlock.getDispensePosition(source, 0.7, new Vec3(0, 0.1, 0))`]** and shoots it along its facing at power 1.1 with uncertainty 6.0 **[read: `ProjectileItem$DispenseConfig$Builder`'s defaults; `ProjectileDispenseBehavior.execute`]**, where the motion is the unit direction plus a random term per axis, times the power **[read: `Projectile.getMovementToShoot`]**. The command writes the direction times the power and no random term **[authored: ADR-0006]**. Gravity is the arrow's own.
- **The arrow is not a holding.** A dispenser's arrow may be picked up **[read: `ArrowItem.asProjectile` sets `AbstractArrow$Pickup.ALLOWED`]**; the command's may not (`pickup:0b`), as a volley's may not **[authored]**: a trap is harm, and what the party can come to hold is the supply proofs' to know.

**The sound is the client's.** The server posts level event 1002 on a launch **[read: `ProjectileDispenseBehavior.playSound`]** and 1001 on an empty fire **[read: `DispenserBlock.dispenseFrom`]**; the pinned client plays `SoundEvents.DISPENSER_LAUNCH` and `DISPENSER_FAIL` (`block.dispenser.launch`, `block.dispenser.fail`) for them, on `SoundSource.BLOCKS` (`block`), at the block's centre, volume 1.0, pitch 1.2 **[read: the client jar's `LevelEventHandler.levelEvent`]** (U2).

**Which items have a command form.** `tools/maintenance/dump-dispenser-acts.py` writes `crates/dsl/data/dispenser-acts-1.21.11.tsv` (beside the other pinned tables `delvewright_dsl` reads, since `DW1165` is declared there): for every item of the pinned item registry, the behaviour class the game's dispenser gives it (`DispenserBlock.DISPENSER_REGISTRY`, and the default of `getDefaultDispenseMethod` for an item that map does not hold), and the command form where one is read. A test holds the row count equal to the pinned item registry's. The forms are a declared list in the dumper, each with its read site, as §2's are.

| Item | The dispenser's act | Command form | Standing |
|---|---|---|---|
| `minecraft:arrow` | an `Arrow` carrying the stack **[read: `ArrowItem.asProjectile`]** | `summon minecraft:arrow` | read |
| `minecraft:tipped_arrow` | the same; `TippedArrowItem` extends `ArrowItem` **[read]**, so the arrow carries what the stack carries, and a bare id carries no potion | `summon minecraft:arrow` | read |
| `minecraft:spectral_arrow` | a `SpectralArrow` **[read: `SpectralArrowItem.asProjectile`]** | `summon minecraft:spectral_arrow` | read |
| `egg`, `blue_egg`, `brown_egg`, `snowball`, `experience_bottle`, `splash_potion`, `lingering_potion`, `firework_rocket`, `fire_charge`, `wind_charge` | a projectile **[read: `DispenseItemBehavior.bootStrap` registers each through `DispenserBlock.registerProjectileBehavior`]**; six of them with a power, a position or a level event of their own **[read: `ExperienceBottleItem`, `ThrowablePotionItem`, `FireworkRocketItem`, `FireChargeItem`, `WindChargeItem`, each `createDispenseConfig`]** | none yet | unsupported: the saved form of each entity is not read |
| the boats and rafts, the minecarts, the buckets, `flint_and_steel`, `bone_meal`, `tnt`, the spawn eggs, armour, the heads, the shulker boxes, `glass_bottle`, `glowstone`, `shears`, `brush`, `honeycomb`, `potion`, `armor_stand`, `chest` | places or removes a block, a fluid or a body, or equips one **[read: each has a behaviour of its own in `DispenseItemBehavior.bootStrap`; what each does is not read]** | none | unsupported |
| every other item | equipped on a body in front when the item is equippable, dropped as an item otherwise **[read: `DispenserBlock.getDispenseMethod`, `getDefaultDispenseMethod`; what either does is not read]** | none | unsupported |

An item with no command form is refused where the trap declares it (`DW1165`), naming the behaviour class and the effect verbs that do what that dispenser would. A row gains a form by a reading entered in the dumper's list with its read site; that is data, and needs no spec.

**What the piece owes the verb.** The anchor names a `dispenser` socket and that cell holds a dispenser (`ClaimKey::AnchorDispenser`, unchanged). A trap that declares an effect on an anchor with no socket is refused (`DW1167`); today it is silent. The cell the dispenser faces holds, in every block it may hold, nothing a body could not pass through (`DW1166`): the projectile is placed 0.2 of a block into that cell (0.3 facing up, 0.1 facing down). And the dispenser is a reader that reads above, so no trigger, and no other origin, stands in reach of it or of the cell above it (`DW1047`).

**Tick cost.** A plate or tripwire trap costs one `execute` per tick, and a second when it is `rearm`; a trapped-chest trap costs none to detect and one when it is `rearm`. A dispense effect adds no line per tick to a trap that also carries a payload, and gives an effect-only trap the cost a payload trap has. The firing itself is four commands in two functions, inside `DW0984`'s chain count like any emitted function.

**How the existing proofs read it.** `DW0342` reads the trigger cell, `reset` and the disarm, none of which moved. `DW0917` reads the trigger block. `DW0363` reads the gate's hardware. `compiler::holders` holds the dispenser as a device, `compiler::edit` keeps a batch off the trap's cells, and `compiler::claims` holds the socket to the piece's bytes. The protection codes read a trap's harm from its declared `lethality`, as they do today; this spec gives them no new volume, and does not prove the shot reaches anything (§12). The PackTest template that loads a dispenser and empties it by the real disarm stands, and gains a second: call `trap_fire_<id>` once per round loaded, asserting each time that the slot holds one less and that one more entity of the form's type stands within a block of `m`; call it once more and assert neither moved.

## 8. The pieces

**The gallery's generator carries no wire to cut.** `gallery/prefab-generator/src/main.rs` names four source blocks (a stone pressure plate, a trapped chest, a sculk sensor, a calibrated sculk sensor) and three readers (an oak trapdoor, plain rail, the calibrated sensor), and no dust, repeater, comparator, torch or dispenser: a scan of the ids its source text holds, set against the redstone table, and a number for the implementation to verify on the pieces it generates. It got that way because the gallery never declared a socket: its one dispense effect is the inert one of §7.

**What the gallery gains** is §10's: a dispenser and its socket, dust at rest, a torch that is a light.

**What proves no wiring remains** is the rule itself, bound: `DW1047` at the gallery's build, its binding line showing every reader judged, at least one reader that reads above, at least one relay at rest and zero pairs.

**What a campaign owes.** A campaign's pieces live in the content repository and are not touched here. When a campaign moves to an engine that holds this spec, each of its pieces that carries a trap keeps the trigger block and the dispenser and loses everything that joined them: dust, repeaters, comparators, torches, tripwire hooks that fed a wire. The dispenser faces the lane, its socket is declared on the trap's anchor, and it stands where no plate, hook, chest, lever or button reaches it or the cell above it. Every other pair the refusal names is repaired by moving one block or by giving the entry a trigger and the exit an effect. A released version of a campaign is built only by the engine it pins and owes nothing.

## 9. The codes

| Code | Tier | Refuses | Quantifier | Kind (ADR-0041 §4.8) |
|---|---|---|---|---|
| `DW1047` (widened) | build; raised at a piece's door with the same code | an origin that can power a reader (§3) | every cell that may hold a reader, against every cell that may hold an origin, in every piece a door judges and every assembled world | validity |
| `DW1000` (retired) | — | — | — | its two arms are `DW1047` |
| `DW1165` | validation | a trap's dispense `item` with no command form (§7) | every trap that declares an effect | validity |
| `DW1166` | build | a trap's dispenser whose facing cell may hold a block a body cannot pass through | every trap that declares an effect and resolves a socket | claim: a declared act that cannot happen |
| `DW1167` | build | a trap that declares a dispense effect on an anchor whose seated piece names no `dispenser` socket, or whose socket holds no dispenser in the assembled world | every trap that declares an effect | claim: a declared act that does nothing |

`DW1047` is declared in `compiler::signal`; `DW1165` in `crates/dsl/src/trap.rs` beside `DW0341`; `DW1166` and `DW1167` in a new `compiler::dispense`, which reads the acts table and resolves the socket, the facing and the mouth for the emitter. Each has its row on the page of its declaring module.

## 10. The gallery, and the pages

**The gallery (spec-0039).** This spec adds no surface to `delvec schema`, so it adds no unit. It owes the two sights of ADR-0041 §8 and a binding for each arm of the rule.

- **A plate fires a dispenser with nothing between them.** The far hall's piece gains a dispenser in a wall, facing the lane of `anchor/march`, and the anchor gains its `dispenser` socket; `trap/plate` keeps the effect it declares. Accepted by perturbation: changing `count` moves the `item replace` line; turning the dispenser in the generator moves the `Motion` and the summon's position; removing the effect removes `trap_dispense_plate`.
- **The rule's arms are each bound in the primary**: a lever that is a prop of a trigger, with no reader in reach (exists); a line of at least two cells of dust at rest; a redstone torch as a light; the dispenser, a reader that reads above. `tools/ci/check-gallery-coverage.py` reads `validation/signal.json` in place of `gate-signal.json` and refuses the gallery when readers judged, readers reading above, relays at rest, origins, or the cells of the shut gates the build examined is zero — every cell of every shut gate, a reader or not, since the primary's gates are iron bars, which read no signal, and the readers in a shut gate are the site-plan point's hatches (the ledger's `gate_cells`; `in_gate` is the binding line's `G`).
- **Refusal probes**, each the primary plus one declared edit: `a-lever-beside-a-door` (`DW1047`, the second sight); `a-lever-over-a-dispenser` (`DW1047`, reached only through the cell above); `a-dust-line-laid-lit` (`DW1047`, a relay not at rest); `a-trap-that-dispenses-lava` (`DW1165`); `a-dispenser-facing-a-wall` (`DW1166`); `a-dispense-with-no-dispenser` (`DW1167`). `a-strongbox-beside-the-hatch` stands. `an-iron-door-beside-a-sensor` is re-coded from `DW1000` to `DW1047`.

**The pages.**

- `docs/reference/compiler.md`: the nav-checks row of the pipeline; the record *No signal opens a shut gate* becomes *No signal changes a block*, keeping its read sites and gaining §2's and §3's; `validation/signal.json`; the trap section, with the act, the ammunition and the tick cost; the entry class and its table. `docs/reference/delvec/compiler/gatesignal.md` becomes `signal.md`; the `sculk` page loses `DW1000`; `compiler::dispense` gains a page.
- `docs/reference/tools.md` and `crates/delvec/data/PROVENANCE.md`: the two new dumpers, the two new columns, the two new tables, each with its hash.
- `docs/reference/prefab-procedure.md`: the anchor's `dispenser` key is the dispenser a trap's command fires from, facing the lane, joined to nothing; a section on what a piece may hold: a source with no reader in reach, a reader with no source in reach, dust at rest, and the refusal a piece meets at its door.
- `docs/reference/web-narrative.md`: the shut-gate row names the rule as it now is.
- The `/new-delve` page (`references/quest-capabilities.md`): a trap's dispenser is fired by the engine and the piece wires nothing; the items with a command form; the repair moves for `DW1047`, `DW1165`, `DW1166` and `DW1167`; the sculk paragraph and the floor-hatch paragraph name `DW1047` alone. Nothing here is a question to a person: where a lever stands relative to a door is the agent's to move.

## 11. What is read, what is unsupported, and who owes it

Read in the pinned jar while this was written, each a class and method named where it is used:

- **R1** the three existing columns and their counts (`redstone-1.21.11.tsv`, header).
- **R2** a dispenser, a dropper and a piston read the cell above (§2).
- **R3** wire and a repeater emit only what they receive, and wire reads wire diagonally (§2, §3).
- **R4** the call sites in the block classes that invoke a `SignalGetter` read, and the position each asks at: `AbstractSkullBlock.neighborChanged`, `BaseRailBlock.updateDir`, `BellBlock.neighborChanged`, `BigDripleafBlock.neighborChanged`, `tick` and `entityInside`, `CommandBlock.neighborChanged`, `CopperBulbBlock.checkAndFlip`, `CrafterBlock.neighborChanged`, `FenceGateBlock.neighborChanged`, `HopperBlock.checkPoweredState`, `NoteBlock.neighborChanged`, `PoweredRailBlock.updateState` and `isSameRailWithPower`, `RedstoneLampBlock.neighborChanged` and `tick`, `ShelfBlock.neighborChanged`, `StructureBlock.neighborChanged`, `TestBlock.neighborChanged`, `TntBlock.neighborChanged` and `onPlace`, `TrapDoorBlock.neighborChanged`, each `hasNeighborSignal` of its own position; `RedStoneWireBlock.getBlockSignal`, `getBestNeighborSignal` of its own position; `RedstoneTorchBlock.hasNeighborSignal` and `RedstoneWallTorchBlock.hasNeighborSignal`, `hasSignal` of the block it hangs on; `DiodeBlock.getInputSignal` and `getAlternateSignal`, the cell behind and the two beside; `CalibratedSculkSensorBlockEntity$VibrationUser.getBackSignal`, the cell behind; `DoorBlock.neighborChanged`, its own and its other half; `DispenserBlock.neighborChanged` and `PistonBaseBlock.getNeighborSignal`, as R2. The `getStateForPlacement` and `setPlacedBy` methods that also read are a player's placing, which a delve does not have.
- **R5** a comparator reads the analog output of the block behind it, of the block beyond a conductor behind it, and of an item frame there (`ComparatorBlock.getInputSignal`, `getItemFrame`).
- **R6** the dispenser's act for a projectile, its defaults, and the thirteen items registered as projectiles (§7).
- **R7** an arrow reads `pickup`, `crit`, `item` and `damage` from its saved form (`AbstractArrow.readAdditionalSaveData`).
- **R8** the pinned command tree holds `execute if items block` and `item modify block` (`commands-1.21.11.json`), and the sound registry holds `block.dispenser.launch` and `block.dispenser.fail` (`sounds-1.21.11.json`).

Unsupported, each owed by a named round of §14 before the row or line it carries ships:

- **U1** every row of `set_by`. The measure is stated; no table is written. Owed by round 1, with the three agreement tests of §6.
- **U2** that level events 1002 and 1001 are heard as `block.dispenser.launch` and `block.dispenser.fail`: the mapping is the client's and is not in the server jar. Paid by round 3, from the pinned client jar's `LevelEventHandler.levelEvent`, read by `dump-dispenser-acts.py` (§7).
- **U3** that `summon minecraft:arrow` with the NBT of §7 is the entity `ArrowItem.asProjectile` builds, that `minecraft:arrow` and `minecraft:spectral_arrow` are the ids of `Arrow` and `SpectralArrow`, and that `set_count` of −1 added empties a slot holding one. Paid by round 3 for `minecraft:arrow`: the gallery's `v06_trap_fire` (one round loaded for `trap/plate`) passed on the pinned server — the call summoned one entity of type `minecraft:arrow` within a block of the mouth and left `Items[0].count` reading 0, so `set_count` −1 added emptied the slot holding one, and the call after fired nothing; the same template with its first shot asserted as 2 failed naming `#tfire_a1` (got 1). `minecraft:spectral_arrow` stands on its read class (`SpectralArrowItem.asProjectile` constructs `SpectralArrow`) until a campaign that dispenses one runs the template.
- **U4** the command form of the ten other projectile items, and what each non-projectile behaviour does. Owed by nobody: each is `unsupported` in the shipped table and refused, until a campaign wants one.
- **U5** that the experimental wire evaluator (`ExperimentalRedstoneWireEvaluator`) reads no cell the default one does not. A delve's world does not enable the experiment; nothing rests on it.

## 12. What it changes in ADR-0041, and what it does not prove

- **Corrected in ADR-0041, same branch.** §4.5 said the reach of power is the one `compiler::gatesignal` models. That model was read for a trapdoor, which asks at its own cell; asked of every reader it misses the four that also ask at the cell above, and wire, which reads wire diagonally. §4.5 and §4.10 item 7 now state the reach as §3 does. §4.5 also said a line of dust is a marking on a floor while its model read every source as on, under which two cells of dust refuse each other; it now states the relay at rest, which is what makes the sentence true.
- **A loosening, in those words.** `DW1000`'s second arm refused a conductor alone in a calibrated sensor's input cell. It is no longer refused: nothing can strongly power that conductor, because any origin beside it reaches the sensor through it and is `DW1047`.
- **A widening that can only turn a build red.** Every other change to `DW1047` refuses more than it did. A campaign that built before may not build after; that is the step.
- **Not judged, and bounded.** A comparator's own `powered` state can change when the container, the cake or the item frame behind it changes (R5). No signal source is involved, the comparator is an origin in every state so no reader stands in its reach, and nothing but that one property of that one cell can follow. An item frame is a body, not a block, and the rule does not see it.
- **Not judged, and owed by step 6.** A reader laid in the state a signal would give it — a lamp laid lit, a door laid `powered` — with no signal to hold it there. Whether it keeps that state is a column of the behaviour table.
- **Not proven.** That a shot leaves the dispenser toward anything, reaches a body, or can be dodged: the first two are the playtest's, the third the designer's. That the table is right about the game: a reader the measurement missed is one a signal could change unseen, and the release comparison of ADR-0041 §4.9 is what would see it. That `set_by` is complete across classes it does not close over.

## 13. The format

No field, variant or default of any stage document changes, so this step takes no `dsl_version`. The doc comments on `Trap`, `TrapTrigger` and `TrapEffect`, which the schema exports as descriptions, are rewritten: a trigger is a block the party sees and the engine detects, and an effect is fired by a command. If the schema's own gate holds an exported description to a version, the round that meets it reports that and is handed a number; it takes none.

## 14. The implementation cut

One feature branch, `feature/no-signal-changes-a-block`; each round keeps its own branch and enters by a local merge. Rounds 1 and 3 share no source file and run together; each adds its own rows to `tools.md` and `PROVENANCE.md`. Round 2 needs round 1 and may run beside round 3, whose pages it does not touch. Round 4 needs rounds 2 and 3.

1. **The tables.** `dump-redstone.py` gains the declared reading list, the two refusals of §2 and the columns `relay` and `reads_above`; `dump-block-behaviour.py` and `block-behaviour-1.21.11.tsv` with `set_by`; in `blockshape`, the readers for an origin (by state), a reader that reads above and `set_by`, and the most adverse answer for an id no table holds; the completeness tests and the three agreement tests of §6; `PROVENANCE.md` and `tools.md`. Proof: both dumpers' `--check` green; a reading removed from the list makes the dumper refuse, naming the method; the tests; the row counts in the commit body. Pays U1.
2. **The rule.** `compiler::gatesignal` becomes `compiler::signal` and judges every reader by §3 and §4; the doors; the emitted-lines test; `DW1000` and `sculk::prove_reach` deleted, their tests moved to the rule that now answers; `validation/signal.json`, the binding line, the coverage gate's reading of it; any pair the widened rule finds in the gallery primary or its overlays repaired by moving one block in the generator, each move listed; the catalog rows and the record in `compiler.md`. Proof: each row of §5 as a unit test, red and green; the perturbations of acceptance criterion 4; the planted piece of criterion 6 at each door; the gallery's binding line in the commit body.
3. **The trap fires by command.** `dump-dispenser-acts.py` and its table; `compiler::dispense`; `DW1165`, `DW1166`, `DW1167`; the detector and `trap_fire_<id>` for every trap, the act, `trap_spend`; the second PackTest; the doc comments of §13; the trap section of `compiler.md` and the `dispense` page. Proof: the emitted lines for each of the four facings a wall dispenser has and for up and down; each code red and green at its pointer; the PackTest template's text for a loaded trap; an effect-only trap's tick lines counted. Pays U2 and U3.
4. **The gallery and the pages.** The generator's dispenser and socket, the dust and the torch; the six probes and the re-coded one; the gallery README and the regenerated baseline; `prefab-procedure.md`, `web-narrative.md` and the skill page. Proof: `check-gallery-coverage.py`, `check-dw-codes.py`, `check-diagnostic-messages.py` and `check-skill-page.py` green; the three perturbations of §10; the gallery's `DW1047 binding` line and its trap tick-line count, before and after, in the commit body.

## Acceptance criteria

Checked against `32339a909`: criterion 9's first clause holds there as a scan and is re-measured on generated pieces; no other holds, and each is what implementation owes. Each states what it binds to.

1. **The signal table is complete and adverse.** `redstone-1.21.11.tsv` holds one row per block of the pinned registry, with `relay` and `reads_above`; `dump-redstone.py --check` is green; deleting one entry of the declared reading list makes the dumper exit non-zero naming the method it can no longer class; `redstone_source`, `redstone_conductor`, `redstone_reader` and the reads-above reader answer `true` for an id the table does not hold. Binds to the registry's block count, printed beside the row count, and to one planted deletion.
2. **Origins and relays.** A unit test holds: wire at `power=0`, a bare `minecraft:redstone_wire` and a repeater at `powered=false` are not origins; wire at any other power and a repeater at `powered=true` are; a comparator is in both states; every other source of the table is. Binds to every source row, the count printed.
3. **The rule, row by row.** Each row of §5 is a test of `signal::prove` that reds or passes as the table says, the refused ones naming both cells and the way the power travels.
4. **Each arm is perturbed toward the vacuous shape.** With `reads_above` forced false the test `a lever over a dispenser` passes where it must red; with every relay forced to rest, `dust laid lit beside dust` passes where it must red; with every relay forced an origin, `dust at rest beside dust` reds where it must pass; with the diagonal arm removed, `dust laid lit diagonally above dust` passes where it must red. Each is asserted by a test that makes the perturbation. Binds to four arms.
5. **Every reader is judged.** On the gallery build, `validation/signal.json` states readers judged equal to cells that may hold a reader, and no count the coverage gate reads is zero; the gate refuses a ledger with any of them zeroed. `validation/gate-signal.json` is no longer written.
6. **One implementation, every entry point.** A piece holding a lever beside a door is refused with `DW1047` by each door §4 names and each the round enumerates, each writing no `.nbt`, and by the build of a world that seats it; the same piece with the lever moved passes each, each printing its binding. No entry point holds a reach rule of its own: all call `signal::prove`. Binds to the doors, their number printed against the commands of the command-line type that write a prefab.
7. **The model covers the emitter.** The emitted-lines test of §4 passes on the tree of every gallery point and prints the `space` lines it enumerated, the lines it covered and each exclusion by name; a `setblock` of a lever planted in an emitted function with no `Write` behind it reds it.
8. **`DW1000` is gone.** No source declares it, no catalog row holds it, `check-dw-codes.py` is green, and the probe `an-iron-door-beside-a-sensor` is refused with `DW1047`.
9. **No wiring.** The generator's source names no dust, repeater, comparator, redstone torch or dispenser beyond those §10 adds; the gallery's build and each of its overlays' print a binding line with zero pairs.
10. **The entry class.** `block-behaviour-1.21.11.tsv` holds one row per block of the pinned registry; `dump-block-behaviour.py --check` is green; the three agreement tests of §6 pass and print the blocks they compared; an id the table does not hold answers all four inputs. Binds to the registry's block count and to the three lists.
11. **The trap fires by command.** For the gallery's `trap/plate`: the tree holds `trap_dispense_plate` with the three lines of §7, its `Motion` equal to 1.1 along the dispenser's facing and its position 0.7 from the dispenser's centre along it and 0.1 up; `trap_fire_plate` holds the two guarded lines; the item modifier ships; the three perturbations of §10 each move the byte named. A unit test emits the act for all six facings.
12. **The trap's refusals.** `DW1165` for `minecraft:lava_bucket` and for `minecraft:snowball`, naming the behaviour class; `DW1166` for a dispenser facing a full block; `DW1167` for an effect on an anchor with no socket; each silent on the repaired document.
13. **The acts table.** `dispenser-acts-1.21.11.tsv` holds one row per item of the pinned item registry; exactly the rows §7 marks read carry a form; `--check` is green. Binds to the registry's item count.
14. **The pinned game.** The second PackTest of §7 passes on the gallery's ladder for `trap/plate`: one arrow and one round less per call, and nothing on the call after the last round.
15. **The tick cost is what §7 states.** The gallery's `tick` holds the same number of trap lines before and after; a unit test of an effect-only plate trap counts two lines for `rearm` and one for `once`.
16. **The gallery and the pages.** The six probes of §10 are refused with their codes; the pages state what §10 lists; `check-gallery-coverage.py`, `check-dw-codes.py`, `check-diagnostic-messages.py` and `check-skill-page.py` are green.

## Measurements this spec states

Written into the commit bodies that land the implementation: the gallery's `DW1047 binding` line; the row counts of the three tables beside the registry counts they are held to; the number of methods in the declared reading list; the emitted-lines test's counts; the gallery's trap tick-line count before and after.
