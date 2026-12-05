# ADR-0041: A creator makes anything the pinned game supports, the proofs read one model of it, and every fact in that model is read, bounded or stated — the engine's knowledge limits what it proves unaided, never what may be made

- **Status**: Draft
- **Date**: 2026-11-28
- **Source**: three requirements, taken as the whole specification. **R1** — a creator can freely make everything the pinned game supports; nothing vanilla can do needs an engine change before a campaign may use it. One thing is outside R1 by the product's own definition: a redstone signal that is carried from block to block or that computes (§4.5). **R2** — everything a creator declares is proven to work as intended, at compile time, by a proof that refuses the build when it fails; the reachability proof is kept whole and is not replaced by a bot playing the game, which is the confirmation before a release. **R3** — vanilla behaviour is not re-checked; it is a constant, established once against the pinned jar. The engine tree at `d878f9528`, read; the measurements of §Measurements, taken at that revision.
- **Supersedes in part**: ADR-0001 and ADR-0015 (§9 names the sentences of each; §4.7 is how ADR-0015's gates are read). Answers ADR-0018's first revisit trigger. Nothing of ADR-0003, ADR-0005, ADR-0006 or ADR-0011 is superseded.
- **Related**: ADR-0040 (Accepted) is what §4.8's reporting and §4.9's keys rest on; spec-0151 specifies both.

## Context

ADR-0001 put every command of a shipped delve behind the compiler and named the price in its own Consequences: every new mechanic needs a DSL feature and compiler support first, "the safety property, not overhead". The tree at `d878f9528` shows that price paid at every wish: 134 spec documents, a format at `dsl_version` 0.89.0, 538 diagnostic codes (M2), and one whole validation ladder over one town-sized campaign taking 21 h 33 min (M1). A rare block in a room, a creature carried in a bucket, a race on mounts each cost engine work before a campaign could hold it.

The cause is one coupling. A stage-5 verb is at once three things: the content it emits (`compiler::emit`, one emitter per object class), the facts the proofs take from it (`compiler::plan`, `compiler::nav`, `compiler::flow`), and the step the bot performs for it (`harness/src/executor/`). Because the proofs are sound only while nothing else writes the game, the verbs are the only content there is, and the set of things a creator can make is the set of verbs. R1 cannot be met by adding verbs faster; it is met only by separating what a creator may **make** from what the engine must **know**.

This record derives that separation from the requirements: what is claimed (§1), what a proof of a claim must know (§2), the ways free content can be made known to a proof (§3), and the design chosen (§4), tested on the project's own history (§5, §6).

## 1. The claims

A claim is an intent a creator declares and the engine proves. The kinds below are taken from what the engine proves at `d878f9528` and from what campaigns have asked for. The catalogue is the engine's own and is closed at any revision: a new kind of claim is engine work (§6, F2); a new kind of content is not.

| Claim | What the creator declares | Proven today by |
|---|---|---|
| **Reachable** | a place the main story, a branch, a side story or a reward needs | the reach graph and the route proofs (`compiler::nav`, `nav/route`, `nav/world/reach`; `DW0311` and its family) |
| **Performable** | an act at a place: a body to talk to, strike or carry; a block to press; an item to use | presence, click boxes, eclipse, seats (`compiler::presence`, `clickbox`, `eclipse`; `DW1026`, `DW0359`) |
| **Attainable** | a gate: flags, state comparisons, a census of bodies | the flow analysis (`compiler::flow`; `DW0203`, `DW0879`, `DW0426`) |
| **Completable** | every quest, every branch and every ending finishes from every state the story can be in | `compiler::analyze` over `compiler::flow`, the story worlds under a stated bound (`DW0927`) |
| **Shut** | a way stays closed until the story opens it, and a step cannot be skipped | `nav::shutmodel`, `compiler::gatesignal` (`DW1011`, `DW1047`, `DW1063`) |
| **Returnable** | no place is entered and not left; a death returns the party to play | `DW0921`, `DW1066`, `DW0322`, the checkpoint proofs (`nav/checkpoint.rs`, `nav/respawn.rs`) |
| **Protected** | harm is seen and can be avoided | the twelve protection codes (M2), over `nav/lethal.rs`, `nav/hazard.rs`, `nav/trap.rs` |
| **Told** | a clue is presented before the step that rests on it; a shut way says how it is learned | `DW1137`, `DW1053`, `DW1054` (`compiler::clue`, `nav/learned.rs`) |
| **Concealed** | a way is not seen and not read about before the story reveals it | `learned: hidden` (spec-0118; `DW1060`) |
| **Present** | a named body is one body, where the story says, when it says | `compiler::presence`, `compiler::cohabit` (`DW1026`, `DW0896`) |

Three things a creator decides are **not** claims, and the engine proves none of them: whether a fight can be won, whether a hazard can be dodged, and whether a timed window is long enough. They are the designer's call and the playtest's to judge.

## 2. What a proof must know

Read against the catalogue, every proof above reads the same six kinds of fact and nothing else. Together they are **the proof model**.

| Fact | What it holds | Read by |
|---|---|---|
| **Space** | the cells of the world, in each state the story can put it in | Reachable, Shut, Returnable, Protected, Concealed |
| **Bodies** | which bodies exist, where, with what size, how they move, whether they harm | Performable, Present, Protected, Attainable (a census) |
| **Holdings** | what the party holds or can come to hold, and what each thing lets a body do | Performable, Reachable (movement), Attainable |
| **Story** | the variables, and each event: where and when it can fire and what it changes | Attainable, Completable, and the dating of every other fact |
| **Harm** | where a body is hurt or killed, and what shows it | Protected, Returnable |
| **Telling** | what is shown or said to the party, and where | Told, Concealed |

Today each fact enters the model by construction, from the verb that also emits the content, and that is the coupling. The design question is therefore exact: **for content the engine did not emit, how does each fact a claim reads come to be in the model, and how far can it be trusted?**

## 3. The design space

Six families were compared. Four are the ones the question names; two more were considered because established practice offers them.

- **(a) Declared contracts over opaque content.** The content is a black box; its author states what it means to the model. This is how game randomisers work: their "logic" is a hand-written access rule per location over items, the solver never reads the game's code, and a rule that disagrees with the game is a known class of defect (the practice of the *A Link to the Past* randomiser and of Archipelago; cited as practice, not as a paper). It is also Meyer's design by contract, with the difference that here nothing verifies the body against the contract.
- **(b) The engine reads vanilla.** The compiler interprets authored content against a model of the game. The established framework is abstract interpretation (Cousot and Cousot, 1977) and, for the narrower question of what a piece of code may write, effect systems (Lucassen and Gifford, 1988). Datapack tooling stops well short of it: the command tree walk in `compiler::commands`, mecha (ADR-0011) and the language servers validate syntax and references, and to this record's knowledge none interprets behaviour (an unsupported claim: no survey was made).
- **(c) Layering by what a claim reads.** Content no claim reads is unconstrained. This is the frame rule of modular verification: code outside a proof's footprint cannot falsify it, and code whose body is unknown is treated as changing anything in its declared frame and nothing else (the `modifies` clause and its "havoc" in ESC/Java, Spec# and Dafny). It is a rule for *when* knowledge is needed, not a way of getting it.
- **(d) The present approach.** Every mechanic is a DSL feature.
- **(e) Simulate the game in the compiler.** A second implementation of the game's dynamics (redstone, fluids, mob behaviour) run at compile time.
- **(f) Monitor at run time.** Emit watchdogs into the datapack that detect a stuck story and recover.

| Family | What it makes free | What it can prove | Cost to build and keep | Where it is unsound | R3 |
|---|---|---|---|---|---|
| (a) contracts | everything inside the box | the story's structure, on the assumption every contract is honest | small: a schema and a dispatch | a contract that over- or under-states; a write the contract does not mention. Closing the second by forbidding writes (this record's previous draft) takes back R1 for every block, body and item | met: nothing vanilla is modelled |
| (b) reading | whatever the model can interpret, written as plain vanilla | sees through content with no second description | open-ended: the ninety command roots of `crates/delvec/data/commands-1.21.11.json`, the `execute` sub-language, selectors, NBT paths, macros, scheduling, every data-driven registry, and behind them the game's own dynamics | a model that is wrong is a silent false proof; a model that is imprecise refuses, and the subset it reads becomes the language authors are held to, which fails R1 by another door | reading *what a command writes* is a constant per command path; modelling *what the game then does* is a second implementation of vanilla, against R3 |
| (c) layering | all content no claim rests on | nothing by itself about content a claim does read | moderate: a footprint for each proof and each piece of content; parts exist (`DW0546`, the reach bank's read sets) | a footprint that is too small | neutral |
| (d) verbs | nothing beyond the verbs | everything, by construction | an engine round per wish, for ever (Context) | where a verb's emitter and its model disagree; found late, on a server | each verb restates some vanilla behaviour in its own way |
| (e) simulate | as (b) | as (b), dynamics included | very large, and re-paid at every pin move | wherever the simulation differs from the jar | violated outright |
| (f) monitor | everything | nothing before a player is in the world | small | it is not a proof | met |

**None of the four named families meets all three requirements alone.** (d) fails R1 by construction. (a) alone either trusts every contract, which is not R2, or walls the content in, which is not R1. (b) alone is unbounded in cost and turns into (e) the moment a claim rests on a mechanism rather than a command. (c) alone proves nothing about what a claim does read. (e) is refused by R3 and (f) by R2.

**The choice is a composition, and each family is used only where it is strong.**

- **(c) decides when knowledge is needed.** Content is free; a fact is owed only where a claim rests on it.
- **(b) is used shallowly, where it is exact and cheap.** The engine reads *names, registry values and what a command writes*. It never reads control flow, and never models what the game does next.
- **(a) is used for the remainder, in a closed vocabulary.** Where a claim rests on what content *does*, its author states that as a **play**: a sequence in the player's own input alphabet, from a state the engine can prove to an outcome the engine can observe.
- **The pinned game is the only interpreter of the pinned game.** A stated play is run, exactly as written, on the pinned server; that is a **trial**. It is what holds a contract to its content without modelling vanilla.
- **(d) survives as a library.** A verb is a play the engine already knows the outcome of.

## 4. Decision

### 4.1 Content is free

**Today.** A campaign is six required stage documents, six optional ones and `l10n/` sidecars (`compiler::load`), parsed with `deny_unknown_fields`; no field holds a command. Every `.mcfunction` is written by `compiler::emit`. A block is admitted when the pinned registry knows it (`crates/dsl/src/blocks.rs`), and `admit::audit` refuses a command block, a structure block, an NBT-bearing spawner and an embedded `Command` (`DW0731`). An item stack carries the components the format has a field for — a name, enchantments, potion contents, a rocket's stars (`crates/dsl/src/stack.rs`) — and a body the variants the format has a field for (`crates/dsl/src/variant.rs`).

**Proposed.**

- **A campaign carries its own datapack resources.** A directory `content/` holds any resource the pinned game loads from a datapack — functions, advancements, predicates, loot tables, item modifiers, enchantments, damage types, dialogs, tags — in the campaign's own namespace. `delvec build` copies each to the player tree in sorted path order with its names resolved (§4.2).
- **An object carries everything the game lets it carry.** An item stack takes a `components` map and a body a `data` map, in the game's own form, beside the fields the format already has. A capability belongs to the object class: there is one such field per class, never one per component.
- **Any value of a pinned registry is admitted.** A block, an item, an entity type, an effect, a sound or a particle is admitted because the registry holds it. No allowlist stands between a registry and a campaign.
- **The story calls content, and content is read by the story.** One effect, `run`, calls an authored function from any effect bundle. One object, a **condition** (§4.4), lets the story read anything the game can test.
- **What refuses free content is validity and danger, never design.** *Validity*: a line the pinned command tree does not accept (`CommandTree::validate_function`, the same walk the emitter's own output passes); an id no pinned registry holds; an unresolved name; a call to a function no tree ships (`DW0497`); a chain over the game's limit (`DW0984`); a signal that could change a block (§4.5). *Danger*: `DW0731` unchanged; a command that acts on the server rather than the world (stopping, reloading, the pack list, operators, bans, transfers) — one class of the table in §4.3; a resource written outside the campaign's namespace, with the one exception §6 F5 states.

### 4.2 Names

Positions are the compiler's, solved from the seed, so an author never knows a coordinate. Authored content therefore names things, and the compiler resolves each name: `{{pos:anchor/den-door}}`, `{{box:region/upper-pond}}`, `{{within:region/upper-pond}}`, `{{body:npc/kelda}}`, `{{score:flag/gate-open}}` (the holder and objective a flag, a datum or a condition is read by, which `if score` takes). `delvec names <campaign>` prints every name a campaign offers, so a name is handed and never typed. A kind states the shape its expansion takes, and the author states the kind: a box is `box` where a command takes two corners and `within` where a selector takes its arguments, and the compiler never infers which from the text around a name. Names are what make shallow reading exact: the engine reads `fill {{box:region/bridge}} minecraft:oak_planks` as *these cells of this region become planks*, before any coordinate exists.

### 4.3 Every fact a claim reads is read, bounded or stated

This is the whole of the reconciliation. For free content, each fact of the proof model that some claim rests on has exactly one of three standings, and the build prints the count of each.

**Read.** The engine derives the fact from the content itself. Reading is deliberately shallow and never guesses.

- *Registry tables.* Four closed tables, each complete over a pinned registry and held to it by a test: every block state has a **behaviour class** (what changes with it: nothing; its own state, when a player's input sets it; cells in a stated range by itself, as a fluid, fire or a falling block does; light only) and three signal properties (source, conductor, reader), which exist to refuse a signal and never to follow one (§4.5); every entity type a **body class** (pushed aside or solid, how it moves, whether it harms, whether it changes blocks); every item component a **capability class** (whether it moves a body, places or breaks a block in adventure mode, protects from death); every command path a **write class** (which fact of the model it can write, or none). Parts of each exist today as separate lists: collision shapes (`crates/dsl/src/blockshape.rs`), body sizes (`nav::entity_dims`), movement items (`nav/movement.rs`, `DW1043`), what the server keeps (`compiler::attached`), the blocks a hand presses (`blockshape::is_hand_pressed`), the signal properties (`crates/dsl/data/redstone-1.21.11.tsv`), fluids, sculk. An entry not yet measured takes the most adverse class of its table, so an unmeasured thing is never a reason to refuse its use.
- *What a command writes.* A line whose target is a name and whose value is a literal — `setblock`, `fill`, `clone`, `place`, `summon`, `teleport`, `give`, `clear`, a score of the content's own set to a constant — is read as an exact change to the model. A line in the function a forced event runs, with no condition on it, is dated at that event, and every later proof reads the changed world: this is the region model the engine already has (`compiler/plan/path/region.rs`: `effect_writes`, `dated_writes`), given a second source.
- *Nothing else.* A guard, a loop, a macro argument, a scheduled call and a score computed at run time are not read. A conditional write is a change that may or may not have happened.

**Bounded.** The engine cannot say what the content does, but can say how far it reaches: its **frame**. A frame comes from a table (a fluid's basin, a falling block's column, an entity type's class), from the exact region of a write whose firing is not known, or from the author where a write's target is computed at run time (`frames[]`: this function writes blocks only inside this region). The rule is the one `DW0546` applies today to an optional write, made general and two-sided: **inside a frame the proofs assume the worst for the claim in hand.** A claim that needs passage, support or presence may not rest on anything in the frame; a claim that needs closure, concealment or safety may not rest on the frame staying shut, hidden or harmless. A claim that holds under the worst case is proven with no further word from the author. This is what makes content no claim reads free, by computation and not by declaration: a fountain of particles in a corner, a fireworks routine, a mini-game's own score-keeping bind nothing.

**Stated.** Where a claim *must* rest on what content does — an objective a script completes, a creature a routine brings somewhere — the author states it as a play (§4.6), and the build takes it as a premise. A premise is named, hashed and counted; it is never implicit. A change of blocks is never a premise: it is a command, so it is read or bounded (§4.5).

**Otherwise it is refused, where it is entered.** A write that reaches a fact some claim rests on, and is neither read, nor bounded, nor the outcome of a stated play, is refused with the line, the fact and the remedies: name the target so it is read; give it a frame; or, for a fact other than Space, state the play it belongs to. A write to the engine's own state (`dw.*` scores, `dw_*` tags, the engine's storage, a body the engine owns selected otherwise than by its name) is refused outright: the story's variables change only through the story's own effects, and content reaches them through conditions.

### 4.4 A condition is how content reaches the story

A **condition** is a declared test, written as the game's own `execute` clauses with names: `if entity @e[type=minecraft:axolotl,{{within:region/upper-pond}}]`, `if block {{pos:anchor/vault-door}} minecraft:air`, `if score #laps kb.race matches 3..`. It belongs to no verb. It is a term of the shared gate (`crates/dsl/src/gate.rs`), so every consumer of `requires_flags` can require one; it is a kind of objective (`when`: the objective completes when the condition holds) and a kind of trigger (`on: when`). The compiler emits the test and its dispatch; the author writes no call into the engine.

The engine reads a condition's clauses the same shallow way. A party member in a region, a body of a kind or name in a region (the census of `crates/dsl/src/state.rs`, generalised), a block in a state at a named place, an item held, a variable of the story: each is an atom the proofs already know how to attain — by the reach graph, by a body's own walk, by a dated write, by a player's input on an entry (§4.5), by a supply the party can reach, by the flow analysis. A clause the engine cannot read (a predicate file, a score of the content's own, entity data) is an **opaque atom**: its truth is a premise, and it needs a play that brings it about, or the build refuses and says so.

This keeps what is right in the idea that a script is free inside and reaches the story only as states and conditions, and departs from it in one respect: the script is not sealed. The engine reads what it can of it, bounds the rest, and does not forbid it the world.

### 4.5 The world is changed by commands; redstone is the two ends of an interaction

Three things change a block in a delve: a command; a player's own input on that cell; and what a block does by itself with no signal — a fluid flows, sand falls — which is a frame from the behaviour table. **A redstone signal is not a fourth.** No signal is carried from one block to another and no signal computes anything. Anything the story does to the world — a bridge that appears, a gate that opens, a room that changes — is written by a command, and redstone blocks stand in a delve only as the two ends of an interaction a player reads directly.

- **An entry** is a block whose own state a player's input sets: a lever thrown, a button pressed, a plate stood on. It is not a list. It is the second behaviour class of §4.3, read per block state from the pinned jar, so a block no campaign has used yet is an entry because the game makes it one, and for whatever a creator wants it for. The engine reaches it as a condition (§4.4): `if block {{pos:anchor/lever-a}} minecraft:lever[powered=true]` is a readable atom, and because the table says a player's use sets that state, the engine derives how it is attained — the place is Reachable and the block Performable — with no play and no premise. The compiler dispatches the condition from the state, by the one test every condition is kept by.
- **An exit** is a block the story acts on where a player sees it: a door that opens, a lamp that lights, a dispenser that fires. It is not a class at all. An exit is acted on by a command and by nothing else, so it is any block a command can write, and what was done to it is a named write the engine reads (§4.3). Where the act is a state, the command writes the state: `setblock {{pos:anchor/vault-door}} minecraft:iron_door[open=true]`. Where the game performs the act only on a signal — a dispenser throwing its load — the command does the act at the block: `summon minecraft:arrow {{pos:anchor/trap-mouth}} {Motion:[…]}`, a read write of Bodies and of Harm. An exit is never powered.
- **A command sits between them, and nothing else does.** The entry's condition is a trigger (`on: when`), or a `when` objective; the function it runs holds the writes, and the path performs the act that brings the condition about. A lever that opens a door is a lever, a condition and one line.
- **A signal that could change a block is refused.** The engine asks one question of the world as assembled and after every write it reads or bounds, in every state of the story: can a cell that may hold a signal source power a cell that may hold a block that reads a signal. The three properties — source, conductor, reader — are measured per block from the pinned jar (`crates/dsl/data/redstone-1.21.11.tsv`), with two readings beside them: which sources only pass on what they receive (dust and a repeater, which at rest emit nothing and are not counted as able to power anything), and which readers also ask at the cell above them (a dispenser, a dropper, the pistons). The reach of power is the one the engine already models — a source's six face neighbours, and the six neighbours of each of those that may hold a conductor (`compiler::gatesignal`) — taken to a reader's own cell, to the cell above a reader that asks there, and from dust that is not at rest to dust one step sideways and one up or down. That model, without the two readings, is `DW1047` today, asked only of the cells of a shut gate. **`DW1047` keeps its number and its model and loses its restriction**: it is asked of every reader; it judges the validity of a world and no longer the Shut claim; and its message names the source, the reader, how power gets from one to the other, and the remedy — move one of them, or have a command do what the signal was for.
- **Nothing is refused by name.** A source with no reader in reach and a reader with no source in reach are ordinary blocks: a redstone torch is a light, a lever is an entry, and a line of dust at rest, which no source reaches, is a marking on a floor.
- A write inside a frame is judged at its worst: a block it may lay is taken to be laid. A frame states the blocks it may lay, by a line's literal or by its author, so there is always a block to judge; a write whose block is not a literal and whose frame states none is refused.

Because no signal changes a block, a block that moves others only when powered — a piston, a dispenser holding a bucket — never acts, and the engine holds no range, no delay and no worst case for a signal. A change of blocks is therefore always read or bounded; it is never stated (§4.6).

### 4.6 A play, and its trial

Mechanics are unbounded; two things about them are closed. A player has a small, fixed alphabet of inputs — go to a place, look at, use the held item, use a block, use or strike a body, break or place a block, sneak, jump, mount and dismount, drop, select a slot, wait. And a proof can observe only the six facts of §2. Every mechanic, whatever is inside it, is some sequence of inputs between a state and an observable outcome. That sequence is a **play**.

```
plays[] { id, given: gate, steps: [ {go: place}, {use-block: place, with?: item}, {use-body: body, with?: item, yields?: stack}, {use-item: item}, {mount: body}, ... ],
          then: { condition?, body?: {id, at} }, within: ticks }
```

- **What the build proves, at compile time, with no server.** The `given` gate is attainable. Every `go` is a route for the body it is made as — a member on foot, or the rider of what the play has mounted — in the world as it stands at that step. Every item a step uses is in supply by then, a stack an earlier step yields included. Every block and body a step acts on is present and can be acted on from a place the party can stand. The `then` is entered into the model as an effect of the play's last step: a condition it makes true is attainable there; a body it moves is where the play says. A stack a step yields is held from that step. A play states no change of blocks. A change to the world is a command (§4.5), by either of two routes: the compiler places a world-edits batch (`crates/dsl/src/world_edits.rs`, `compiler::edit`, the existing `apply-edits`), or the engine reads the author's own named writes. Either way the change is dated, a declared change to the world declares the changed world, and **every proof of every later leg is run again on it**.
- **What a step may be.** A step is **performed** or **granted**. A performed step is one a test body can do exactly. A granted step is one that takes skill, luck or a creature's behaviour — win this fight, ride this course, herd these goats — and its *result* is applied by command, as a fight's is today (`compiler/plan/path/mock.rs`, `harness/src/mock.ts`). The engine proves a granted step's place and means and nothing about its difficulty; the count of granted steps is printed.
- **The trial.** From a play alone the compiler generates one test: establish `given` with the engine's own functions, stand a test body where the play starts, perform each step (a `go` is a teleport — the route was proven), and assert `then` within `within` ticks: the condition holds, the body is where it was said to be, each stack a step yields is held after it, and no cell changed outside the writes and frames of the content the play ran. A trial is run by `delvec trial`, on the pinned server, over the campaign's own built world, on a server started for it alone; its verdict is keyed by the premise's hash (the play, the content it calls, the cells it stands in), the generated test's own bytes and the pinned instrument, and is recorded with that key in the campaign's `.out/trial-ledger.json`, outside the build tree, whose bytes depend on the build's inputs alone. It runs when its key moves; it walks nothing, and costs one start of the pinned server.
- **How the two fit.** `delvec build` stays what ADR-0005 says the static layer is: no Minecraft process. It refuses when any claim fails, and it prints, for the claims it proved, how many rest on premises and how many of those premises have a green trial at their current hash. A round's loop is build, then the trials whose hash moved. Staging and release refuse a campaign with an untried or red premise.
- **One description, three readers.** The same play is what the proof reads, what the trial performs and what the bot performs before a release (`harness/src/executor/` takes its steps from it). A new mechanic adds no proof code, no test template and no bot step.

**Recommended, and adopted here: a trial is a separate command, not a pass of the build.** Running the server inside every build would make a proof wait on a process and make the server a dependency of compiling; keeping the trial beside the build keeps every static refusal as fast as it is today, and loses nothing, because a premise cannot reach staging untried.

### 4.7 A verb is a play the engine already knows

A stage-5 objective or effect of today — `kill`, `talk-to`, `collect`, `interact`, `open-gate`, `spawn-wave`, the race, the vehicles — is content whose facts the engine has by construction: read, with no premise and no trial. Nothing in the format is removed by this record. What changes is ADR-0015's direction of travel. A new mechanic is first written as free content, with conditions and plays; it is promoted to a native surface when a second campaign repeats it or when its premise is worth converting into a derivation. Promotion is an optimisation — it removes a premise and a trial, or a file a second campaign would write again — and is never a precondition for a campaign to ship the mechanic.

**What an agent authoring a campaign does.** When the story wants something the format has no surface for, the agent writes it as the campaign's own content and goes on. It asks nobody, waits for no engine change and records nothing as a blocker; the content, committed with the campaign, is the whole record. What stays an engine limit is only what content cannot hold: content the engine refuses (§4.1, §4.3), and a claim of a kind the engine does not prove (§6, F1 and F2). A "capability gap" names those and nothing else.

**ADR-0015's two gates, as they are read.** A fired gate admits a promotion; it never orders one. A mechanic that stays content for ever is a success case, as ADR-0015 says of a composition.

- **(a) The second-campaign gate** fires when two different campaigns state the same play or carry the same content. Repetition is the whole of the evidence: no campaign has to show that its content is clumsy, and none records a pain.
- **(b) The machine-proof gate** fires when a premise is worth converting into a derivation: a claim rests on a stated play, on a granted step or on an opaque atom, and a verb would give the proof that fact by construction. The promotion names the premise and the trial it removes. Its evidence is what the build already prints for one campaign — the count of premises, of granted steps and of claims refused inside a frame (§4.3, §4.6). A new kind of claim is not a promotion; it is engine work (§6, F2).

**The same play, the same content.** Two plays are the same when, with every id erased, they agree in the kinds of their steps in order, in the class of the object each step acts on (a place, a block, a body, an item) and in the kinds of their `then`. Two content files are the same when their bytes agree once each campaign's own namespace and the id inside every name are erased. Either is a candidate, never a verdict: whether two candidates are one mechanic, and what verb states it, is a reading made by whoever develops the engine.

**Who detects it, and with what.** Not the agent authoring a campaign, whose campaign needs nothing from a promotion. The engine's developer does, with one instrument over the artifacts of record:

- *Obligation.* For a set of campaigns, report every group of same plays and every group of same content files that spans two or more of them.
- *Input.* Campaign directories, each read through the engine's own loader (`compiler::load`) and never by a second parse. The gallery is the engine's own campaign and is not one of them.
- *Output.* One report: each group with the campaigns, ids and paths in it and, for a play, whether its claim rests on a premise and how many of its steps are granted; then the binding, computed from what was read — campaigns, plays and content files, each with its denominator. A candidate does not set the exit status. The instrument refuses only an input it cannot load.
- *Proof.* Two fixture campaigns that state one play under different ids are reported as one group, and changing the kind of one step dissolves it; the same pair of tests for a content file and one changed line; one campaign alone reports zero groups with its counts stated.
- *Form and time.* A subcommand of `delvec` (ADR-0023), because it reads through the loader. It is specified when two campaigns carry plays or content; before that it has nothing to bind to, and no gate is built on it at any time.

**What a promotion produces.** A verb: a surface of the format whose content the engine emits and whose facts enter the proof model by construction — read, with no premise and no trial. Its spec names the gate that fired, and the two campaigns or the premise; it owes its gallery element like any surface (spec-0039). A campaign already carrying the mechanic as content is not changed by it.

### 4.8 What refuses

R2 and the rule that a check judges only what its author declared give one test for every diagnostic: **it refuses if it judges an input's validity, the engine's own output, a danger, a claim of §1, or the player's protection; otherwise it reports.**

- The twelve protection codes keep refusing, and read free content as they read emitted content: a `damage` or `kill` that can reach a player is a write of Harm, and must lie inside a declared hazard so that what shows it and how it is avoided can be judged.
- A check that judges how a place looks, how a fight is tuned or how a story reads, where the campaign declared no such intent, reports to `validation/craft-report.json` and does not set the exit status. A campaign makes one binding by declaring the intent — "play happens in the light", "every task can be found" — in its world document, and the check then judges a declaration and refuses.
- M2 holds the previous reading of the 538 codes: 378 refuse, 160 report. By the test above three of its report-side families are claims and move back: a shut way got round (Shut; of its three codes `DW1047` becomes the signal rule of §4.5 and refuses as validity), declared and inert (a declared thing that does nothing has not worked), and the click-target half of bodies (Performable). The kind is declared per code in `dw_code!` and printed by `delvec codes`, so the census becomes a computation.
- Moving a check from refusing to reporting is a loosening, declared in those words, for exactly the codes whose kind says so. It rests on ADR-0040: once no emitted byte is written from a check's result, a check that reports cannot change the tree.

### 4.9 A round, and a release

- A round rebuilds and re-tests only what it changed. Each proof is keyed by the hash of what it read — which the footprints of §4.3 already compute — and takes its verdict from `<campaign>/.out/` when the key is unchanged; a test holds a build taken from the store equal, file for file and verdict for verdict, to a cold one (`tests/it/proof_store.rs`), as `tests/it/reach_cache.rs` does for the reach bank. A round that edits only `content/` reads no world cell.
- The full ladder runs once, before a release, from a cold build: every trial, PackTest, the bot on the critical path and on each story world, each performing the stated plays.
- The release run adds one comparison no round can make: after the bot's walk, the world is read back and every cell outside a dated write or a frame is compared with the model. A cell that changed where the model said nothing could is a finding against the content that changed it — or against the verb whose emitter and model disagree.

### 4.10 Where this is unsound, stated plainly

1. **A trial is a test, not a proof.** It establishes that the play produces its outcome from one state. A mechanism that works from that state and fails from another — after a half-finished attempt, with two players at once, in another order — passes its trial. The bot's walk and the playtest are what meet it.
2. **A frame the author declared is not proven.** A write whose target is computed at run time is bounded by the author's word. A trial fails when it sees a cell change outside the frame, and the release comparison does the same over the whole walk; a write neither run exercises is not seen.
3. **A granted step is not judged at all**, by design.
4. **A table can be wrong about the game.** Its completeness over the registry is tested; its correctness is a reading of the jar, recorded with its read site, and a wrong row is a hole in every proof that reads it.
5. **A conditional write is only bounded.** Content that opens a way under a condition the engine does not read is never leaned on, so some worlds that would play are refused until the author dates the write or states the play.
6. **Shallow reading of a selector.** Whether a selector can match a body the engine owns is judged from its text (the engine's tags are reserved; a selector that names none of the content's own tags and is not `@s` is taken to reach them). A selector built at run time is not read, and is refused where it writes.
7. **The signal rule is as good as its measured properties, its two readings and its model of reach.** The model reads every source but dust and a repeater at rest as on and strong toward every face, so it can only refuse more. It does not see what a comparator measures behind it, which can change that comparator's own state and nothing else. A block the measurement missed as a reader is one a signal could change unseen; the release comparison of §4.9 is what would see it.

### 4.11 How R3 is met

Vanilla knowledge has exactly two homes. The **tables** of §4.3 are constants, each row established once against the pinned jar and recorded with its read site in `docs/reference/`. The **pinned game itself** runs every trial, so no behaviour of the game is described twice. No check of vanilla behaviour recurs: a trial judges what a campaign's content decides — does *this* contraption open *this* door — which is the layer the methodology gives to tests on a running server.

## 5. The design walked through ten wishes

Each row is a wish the project has met or will. *Before* names what it cost at `d878f9528` or earlier.

**1. A rare block in a room — a dragon egg in a den.**
*Writes:* the block, in the den's prefab or batch. *Proves:* the id is in the pinned registry; the behaviour table gives its class (it moves itself when touched, within a stated box), so no claim may rest on the egg staying in its cell and the routes through its box must not hang on one cell it could come to rest in. *Refuses:* "the way to `anchor/den-bed` is one cell wide at [x y z], inside the box where `minecraft:dragon_egg` can come to rest; widen it or move the egg". *Before:* the building palette's allowlist refused the block and an engine round removed the list.

**2. A creature carried in a bucket and released anywhere in a pond.**
*Writes:* a `when` objective on `if entity @e[type=minecraft:axolotl,{{within:region/upper-pond}}]`; a play — at the lower pond use `water_bucket` on `body/pip`; go to `region/upper-pond`; use the held item — whose `then` is that condition. *Proves:* the bucket is in supply; the creature is present; a place to stand beside it is reachable; the upper pond is reachable from there; **some cell of the region**, not one marked block, takes the use. *Trial:* fails on the pinned game — an adventure-mode player cannot pour a bucket they filled themselves (`docs/reference/fishing-buckets-and-cat-coats.md` §2) — and says which step did not produce its result. The creator then hands over a bucket carrying `can_place_on` through `components`, or pours by an authored function; either is content. *Before:* a use-item trigger arm, an interaction over an area, a fix to a click box, and the jar reading itself, each an engine round.

**3. A mounted race with checkpoints.**
*Writes:* the race's own logic as functions (order of checkpoints, a rival's lap, the results board) with its own scores; a condition on its finished score; a play — mount `body/pig-1`; go, *as a rider on a pig*, to each checkpoint region in order — with the riding granted and the routes proven. *Proves:* each leg is a route for a rider of that size. *Refuses:* "leg 4 has no way for a rider on a pig: the door at [x y z] is two high and the pair needs three". *Before:* spec-0139 and spec-0140, with `DW1117`, `DW1144` and the rider-headroom work. The race stays a library verb; the walk shows a second mounted game would not need the engine.

**4. An NPC that leads the party through a hidden route.**
*Writes:* the existing `move-npc` legs; where the body cannot follow (a cat at a ladder), `teleport {{body:npc/kelda}} {{pos:anchor/ladder-foot}}` in a function a cutscene step runs. *Proves:* the line is read exactly — a named body to a named place, at a forced step — so Present holds after it; each walked leg is a route for that body (`DW0452`); the way is Concealed until its step. *Refuses:* a walked leg the body cannot make, naming the move. *Before:* a carry for a body mid-scene was a verb to add.

**5. A door or bridge that story progress opens.**
*Writes:* either of two, both commands. A `by-effect` batch the compiler places. Or `fill {{box:region/bridge}} minecraft:spruce_planks` in the function the objective's completion runs — read, dated, and the far bank proven on the changed world. *Refuses:* "the way to `anchor/far-bank` needs the bridge; the line that lays it is under `execute if score …`, which the engine does not read: move the condition to the event's gate, or state the play". *Before:* every block mechanic the batch verbs did not cover was an engine verb.

**6. A side story behind an inconspicuous entrance.**
*Writes:* the story as a branch; its entrance as a `hidden` way; its reward — a sword enchanted past the normal maximum, with an enchantment of the campaign's own — as a stack with `components` and an enchantment file in `content/`. *Proves:* every place the side story needs is Reachable once it is entered; the entrance is Concealed and lies on no route the main line is forced through; the reward's components are valid and none moves a body. *Refuses:* "the entrance `way/den-ladder` lies on the forced route of `obj/find-the-fireworks`". *Before:* each new component on an item was a field of the stack and a pair of codes.

**7. A boss fight with phases.**
*Writes:* a `kill` objective on a body with its `data`; phase functions that read its health, summon helpers and change the arena. *Proves:* the arena is Reachable and Returnable; the phase writes are conditional, so they are bounded by `region/arena`, and the way out after the kill may not rest on the arena as the phases leave it — so the function the kill's completion runs lays the way out with a named write, which is read and dated. A helper summoned near a checkpoint meets `DW0478`; a phase that damages players in a volume must be a declared hazard (`DW0891`). *Refuses:* "the function `boss/phase-3` damages players in `region/arena-floor` and no declared hazard covers it". *Before:* phases were a feature to design.

**8. A lever puzzle that opens a vault, and a plate that fires a dispenser, which nobody has asked for.**
*Writes:* three levers and an iron door in a prefab, with nothing between them; a `shut` way; a `when` trigger on `if block {{pos:anchor/lever-a}} minecraft:lever[powered=true]` and the same of lever C and `[powered=false]` of lever B, running a function whose one line is `fill {{box:region/vault-door}} minecraft:air`. For the trap, a plate, a dispenser the player sees facing them, a declared hazard over the lane between, and a `when` trigger on the plate's state running `summon minecraft:arrow {{pos:anchor/trap-mouth}} {Motion:[…]}`. *Proves:* each lever can be reached and used, so the condition is attainable with no play; the line is read and dated, the vault is Reachable on the changed world and Shut before it; the arrow is a write of Harm inside a declared hazard. No premise, no trial. *Refuses:* "`minecraft:lever` at [x y z] can power `minecraft:iron_door` at [x y z] through the block between them; a signal changes no block in a delve: move one of them, or open the door from the function the lever's condition runs" (`DW1047`). *Engine change:* none.

**9. A sword with an effect of its own.** An enchantment definition in `content/` and a stack that carries it. No claim reads it; it is validated and shipped. *Engine change:* none. This is the first step of §8.

**10. A timed parkour.** The existing `limit` and the reach graph's jumps prove each jump exists; whether the clock is fair is the designer's. Nothing new.

## 6. What the design does not handle

- **F1. A way of moving the reach graph does not fly.** A flying mount, a glide with rockets, a dash. The creator is not stopped: the `go` is granted, the trial teleports, and the count of unproven routes is printed. But the place is then *asserted* reachable, not proven. Proving it is engine work on `compiler::nav`. Space and movement are the one body of game knowledge the engine cannot delegate, because they are what the proof is made of.
- **F2. A new kind of claim.** "This room is seen from that balcony", "two players must cooperate here". A new intent to be *proven* needs a proof, which is engine work. Using the content without the claim needs none.
- **F3. A mechanism with no repeatable trial.** One that rests on a creature's behaviour, on random ticks or on timing a test body cannot hold. Its steps are granted, and only the playtest judges it.
- **F4. A world made at run time.** A maze drawn by random at play time lies wholly inside a frame; nothing inside it can be proven solvable. The same maze generated at authoring time is a prefab and is proven as any place is.
- **F5. Content that changes a constant.** A resource that overrides one of the game's own — adding a block to the tag that makes a block climbable — changes a fact a table was derived from. It is refused naming the table, until the table is derived from the campaign's data instead of the jar's; that is engine work, per table.
- **F6. Play for more than one.** A trial uses one test body. What a mechanism does with four players is unproven here, as it is for a verb until the party bot walks it.
- **F7. A mechanism made of signals.** A clock in dust, a combination lock in repeaters, a piston door. It is not content a delve holds (§4.5), by the product's definition and not for want of engine work. The same puzzle is written as conditions over its entries and commands on its exits, and is then read whole; what is lost is the circuit as a thing to look at working.

## 7. What the engine becomes

- **Stays, whole.** The map and prefab pipeline (ADR-0004, ADR-0022, ADR-0032). The assembled world, the reach graph and every route proof. The flow analysis and the story worlds. The dated region model. Light, hazards and the protection proofs. Determinism (ADR-0006): `content/` is an input like any other, copied in sorted order, and the double compile covers it. The staged documents (ADR-0002) as the spine of a campaign and the artifact of record (ADR-0012). The command tree walk and mecha's cross-check (ADR-0011), now over authored lines too. PackTest and the bot (ADR-0005).
- **New, and small.** The `content/` copy and the names. The `run` effect and the condition. The four tables, gathered from the lists that exist. The three standings and their accounting. Plays, the trial generator and the trial ledger. The `components` and `data` fields. `DW1047` asked of every reader.
- **Shrinks.** The growth of the format: a mechanic no longer needs a verb. The bot's executor: one performer makes the inputs of the alphabet, for a play and for a verb's step alike, and the step kinds whose acts are those inputs go. The refusing half of the craft checks. Lists that admit by exception. A trap piece's hardware: it carries its trigger and its dispenser and no wire, and the trap verb fires by command.
- **Goes.** The rule that every command of a shipped delve is compiler output. Every signal that changes a block: the wiring a trap piece carries from its trigger to its dispenser, which `compiler/emit/trap.rs` relies on today, and `DW1047`'s restriction to shut gates. Nothing owes compatibility to the format's present shape: a verb whose whole content a condition and a play express as well is a candidate for deletion at the time, not a commitment now.

## 8. Order of work

Each step is useful alone and leaves the tree shippable.

1. **Free content no claim reads.** The `content/` copy, the names, validation by the command tree and the registries, the write-class table with exactly one rule — a write that reaches the proof model is refused — the `run` effect, and `components` on a stack. Days. *Seen on the town:* the reward sword gains an enchantment and an effect written in the campaign, and a side game keeps its own score, with no engine change.
2. **Conditions.** The gate term, the `when` objective and trigger, the readable atoms. Content now drives the story wherever the engine can derive how the condition is attained.
3. **Plays, with every premise untried.** The schema, the static proofs of a play's `given` and steps, the premise count in the build's output, the staging refusal.
4. **Trials.** The generator, `delvec trial`, the ledger. *Seen:* the pond carry authored as content, its first trial red for the reason the jar reading found.
5. **No signal changes a block.** `DW1047` asked of every reader; the entry class of the behaviour table, read from the jar; the trap verb fires its dispenser by command and its pieces lose their wiring. Independent of steps 1 to 4, and owed before step 6. *Seen in the gallery:* a plate fires a dispenser with nothing between them, and a lever beside a door is refused.
6. **Content that writes the world.** Exact reading of named writes, frames, the two-sided worst case, the behaviour and body tables, the entry as a readable atom. *Seen:* two levers thrown and a third left down open a vault by one authored line (the gallery's works).
7. **The bot performs plays.** The executor's step kinds whose acts are inputs of the alphabet collapse into it, each written as inputs by the compiler, which knows the verb's play. A dialog's button, a container's screen and a fight are not in the alphabet of §4.6, and stay step kinds of their own.
8. **Kinds of check, and reporting** (after ADR-0040). **Proofs keyed by what they read.** Independent of steps 2 to 7 and may run beside them.
9. **Promotion reversed.** ADR-0015's gates are read as §4.7 states them. Every live page and skill instruction that tells an author to wait for a surface says to write content, and a capability gap names only what content cannot hold. The step is documents and skill pages: it changes no format, no tool and no gate. What it can say is bounded by the steps on the tree: a page states a play only once step 3 has landed, a trial once step 4 has, and content that writes the world once step 6 has.

Each step but the ninth needs a spec; steps 1, 2, 3 and 6 change the format and take a `dsl_version`; step 5 changes what a world may hold and what the trap verb emits.

## 9. What this supersedes

- **ADR-0001, Decision.** "The LLM writes campaigns in a structured, schema-enforced JSON DSL" stands: the documents are where a campaign's story, claims, plays and world plan are stated, and they remain the artifact of record. "A deterministic compiler translates DSL into a loadable datapack" stands. "The LLM never emits raw mcfunction; every command in a shipped delve is compiler output" is superseded: every command in a shipped delve is compiler output, or a line of the campaign's own content that passed validity and danger and whose every write a claim rests on is read, bounded or stated.
- **ADR-0001, Context.** "A single place where all game commands originate" is superseded by: a single place where every fact a proof reads originates, the proof model.
- **ADR-0001, Consequences.** The first three stand. The fourth — a DSL feature and compiler support per mechanic, "the safety property, not overhead" — is superseded. Its revisit clause has fired.
- **ADR-0015, Decision.** "A new mechanic is first expressed as a composition of existing primitives" stands, with a campaign's own content, its conditions and its plays among the things composed. Gate (a) stands in its first half and is superseded in its second: "AND the compositional expression is demonstrably clumsy there" no longer binds, and repetition across two campaigns fires the gate (§4.7). Gate (b) stands, read as §4.7 reads it. "Campaigns blocked on an unpromoted mechanic record the pain in their GENERATION.md — that record is the evidence for gate (a)" is superseded: no campaign is blocked on an unpromoted mechanic, and the evidence is the campaigns' own plays and content. The concurrency rule and the Consequences stand.
- **ADR-0018 §8** named the campaign-semantics half as having no hatch and set a revisit trigger for it. This record is that revisit.
- **ADR-0005** is not superseded. Its static layer gains authored lines and the premise count; its dynamic layer gains trials, which are its PackTest assertions "for mechanisms", generated.

## Measurements

**M1 — one whole ladder over the town campaign.** Instrument: the ladder's own logs on the build machine (16 threads, Ryzen 7 7800X3D), engine `6978117ff`, content `f2b277b10`; wall times from the phase markers the ladder writes and the files' modification times; the build's from `/usr/bin/time -v`, which agrees with the two modification times around it to the second.

| Phase | Wall | Note |
|---|---|---|
| `cargo build --release` | 2 min 09 s | cargo's own figure |
| `delvec build` | 26 min 58 s | user 10,778.84 s, 675 % CPU, peak resident 7,490,660 kB; 2,014 chunks, 35,174,530 cells |
| PackTest | 2 h 52 min 24 s | 529 game tests, "complete in 2.860 h" by the server; 2 required tests failed |
| Bot, critical path | 29 min 40 s | passed |
| Party run | 30 min 09 s | |
| Story worlds | 17 h 11 min 40 s | 54 of 56 selected, 2 skipped by name, two at once; 53 passed, 1 ended in an infrastructure failure with no run report; exit 1 |
| **Whole** | **21 h 33 min 00 s** | red |
| One story world re-run | 48 min 43 s | the world that had failed, selected by hand; the one partial run the logs hold |

The static layer is 27 minutes of the 21 h 33 min; the rest is the dynamic layer. Not measured: the wall time of each pass inside `delvec build` (the instrument exists — `DELVEC_PHASE_TIMING` — and that run did not set it), and a one-place rebuild, of which the logs hold none; by the reading above there is no path shorter than the whole build, so its cost today is the 26 min 58 s row, and that is a reading, not a run.

**M3 — the town's proof states today.** Instrument: the binding lines `delvec build` printed in the same run's `build.log`. 56 story worlds planned (M1's rung ran 54 of them). Reach graphs: 98 memoised over the run, one per distinct world — 5 the configurations the reach binding counts, 93 premise variants and counterfactuals — over 28 closures, the largest 533,663 rest states. The elective search ran 1,028 participations, at most 512 per selection. Validation worlds written: 16 named story states, 9 distinct by sha256, 8.7 to 9.0 s each to write. The light survey was charged 1,842,925 of a ceiling of 2,924,704,800. **The reach stage's cost per state is not measured**: the run did not set `DELVEC_PHASE_TIMING`. The one bound the log gives is that the whole build is 1,618 s, so the mean reach graph cost at most 16.5 s of wall.

**M2 — the diagnostics by kind.** Instrument: `tools/lib/dwcatalog.catalog_rows()`, the catalog's one reader, at `d878f9528`: 538 rows over 154 pages, 0 detached. Cross-check: 538 distinct quoted `DW` literals under `crates/*/src`. Kinds assigned by one reading of the opening of each row, every row assigned once.

| Kind | Codes | Outcome |
|---|---|---|
| Validity — the input is malformed, unresolved, unknown to the pinned game, or cannot be built as written | 243 | refuses |
| Danger — the injection forbid (`DW0731`, and `delvec schem`'s strip, `DW0700`) | 2 | refuses |
| Licence (`DW0741`) | 1 | refuses |
| Determinism (held by tests and a CI job, not by a diagnostic) | 0 | refuses |
| Engine — the engine's or a tool's check of itself | 46 | refuses |
| Story completability | 74 | refuses |
| Protection — harm a player cannot see or cannot avoid | 12 | refuses |
| **All that refuse** | **378** | |
| Craft | **160** | reports |


*Story completability, 74:* `DW0123` `DW0171` `DW0172` `DW0191` `DW0195` `DW0198` `DW0201` `DW0202` `DW0203` `DW0204` `DW0306` `DW0307` `DW0311` `DW0312` `DW0314` `DW0315` `DW0316` `DW0317` `DW0325` `DW0327` `DW0358` `DW0359` `DW0410` `DW0426` `DW0445` `DW0452` `DW0470` `DW0471` `DW0472` `DW0482` `DW0492` `DW0510` `DW0511` `DW0525` `DW0526` `DW0544` `DW0546` `DW0548` `DW0816` `DW0817` `DW0819` `DW0829` `DW0831` `DW0837` `DW0847` `DW0849` `DW0850` `DW0858` `DW0877` `DW0879` `DW0920` `DW0921` `DW0924` `DW0937` `DW0985` `DW0991` `DW1028` `DW1030` `DW1037` `DW1041` `DW1044` `DW1066` `DW1068` `DW1080` `DW1084` `DW1089` `DW1091` `DW1098` `DW1099` `DW1107` `DW1118` `DW1123` `DW1124` `DW1143`. Ten of these a first reading had filed as craft and a second, asking whether a story's completion rests on the rule, moved: `DW0359` `DW0511` `DW0816` `DW0817` `DW0819` `DW0829` `DW0831` `DW0850` `DW1030` `DW1044`.

*Protection, 12, and craft, 160 — the codes that stop refusing — by family:*

| Family | Codes | |
|---|---|---|
| Protection — keeps refusing | 12 | `DW0322` `DW0342` `DW0355` `DW0388` `DW0473` `DW0478` `DW0891` `DW0899` `DW0938` `DW0943` `DW0958` `DW0998` |
| Light, sight and pictures | 20 | `DW0210` `DW0211` `DW0308` `DW0347` `DW0349` `DW0724` `DW0821` `DW0890` `DW0893` `DW0895` `DW0900` `DW0944` `DW0946` `DW0947` `DW0948` `DW0956` `DW0978` `DW0979` `DW1033` `DW1034` |
| Text, telling and guidance | 31 | `DW0187` `DW0188` `DW0330` `DW0331` `DW0429` `DW0512` `DW0860` `DW0861` `DW0862` `DW0863` `DW0909` `DW0910` `DW0912` `DW0961` `DW0981` `DW0982` `DW0983` `DW1016` `DW1017` `DW1031` `DW1032` `DW1045` `DW1049` `DW1051` `DW1053` `DW1054` `DW1055` `DW1056` `DW1060` `DW1085` `DW1137` |
| Encounter patterns and tuning | 27 | `DW0370` `DW0372` `DW0373` `DW0374` `DW0376` `DW0378` `DW0379` `DW0380` `DW0389` `DW0393` `DW0440` `DW0442` `DW0444` `DW0469` `DW0476` `DW0487` `DW0491` `DW0493` `DW0496` `DW0499` `DW0913` `DW0914` `DW0915` `DW0922` `DW0923` `DW0936` `DW0968` |
| Story coherence, cast and branches | 27 | `DW0120` `DW0132` `DW0197` `DW0351` `DW0460` `DW0461` `DW0462` `DW0463` `DW0466` `DW0467` `DW0480` `DW0481` `DW0483` `DW0484` `DW0485` `DW0846` `DW0866` `DW0867` `DW0868` `DW1025` `DW1026` `DW1029` `DW1079` `DW1104` `DW1111` `DW1112` `DW1140` |
| Declared and inert | 16 | `DW0454` `DW0501` `DW0502` `DW0522` `DW0523` `DW0527` `DW0540` `DW0901` `DW0949` `DW0950` `DW0954` `DW0986` `DW0992` `DW0994` `DW0995` `DW0997` |
| Bodies and click targets | 14 | `DW0350` `DW0422` `DW0450` `DW0451` `DW0453` `DW0489` `DW0542` `DW0878` `DW0896` `DW1024` `DW1038` `DW1103` `DW1110` `DW1113` |
| World-building craft | 22 | `DW0318` `DW0320` `DW0344` `DW0352` `DW0353` `DW0430` `DW0780` `DW0800` `DW0820` `DW0822` `DW0833` `DW0838` `DW0851` `DW0854` `DW0881` `DW0885` `DW0886` `DW0990` `DW1000` `DW1001` `DW1057` `DW1076` |
| A shut way got round | 3 | `DW1011` `DW1047` `DW1063` |

29 of the 246 rows on the two design sides mention "advisory" or "warning" — a count of mentions, not a reading of severity — so some of the 160 already only report. The assignment is a single reader's judgement over the opening of each row. The line between validity and completability no longer decides anything, both refuse; the line that decides is the one around the 160, and it is the one to re-read code by code when the kind is declared.

## Open technical questions, each with the default work starts from

- **The syntax of a name.** Default `{{kind:id}}`, refused when unresolved; changed only if it collides with a form the pinned game parses.
- **Validating a JSON resource before a server loads it.** Default: ids are checked against the pinned registries at build; structure is checked by the first trial's load log, which fails on any resource the server refused, with resources loaded against resources shipped. A vendored schema is adopted only if its licence is verified (ADR-0013).
- **How deep reading goes.** Default as §4.3 states and no deeper: guards are never read. The trigger to deepen is a measured count of premises that one more readable form would remove.
- **A dragon egg's and each other self-moving block's class.** Default: the most adverse class of the table until its row is measured.
- **Whether a play may state what must *not* happen** (the wrong order does not finish the game). Default: not in the first spec; a second play with a negated `then` is the natural form.
- **How a command does a dispenser's act.** Default: the command produces what the dispenser would — a `summon` at its mouth, the game's own sound — and the dispenser is never powered. The alternative, a command that lays a signal source in a face neighbour and lifts it in the same function so that the game's own dispense runs, is taken up only when a campaign needs a dispense behaviour no command reproduces, and then as one read form judged by the same model of reach.
- **A reader's state written with no signal.** Whether the game keeps it or reverts it at the next neighbour update is a fact of the block, one column of the behaviour table. Default: the most adverse class — the cell is a frame over both states — until the row is measured.
- **Whether a command block's command is read as a function line.** Default: no; `DW0731` stands and an authored function is the legible home for a command.
- **Which craft intents the skill hands a new campaign by default.** Default: those a player would be stuck or lost without — light where play happens (`play-in-light`), a task that can be found (`tasks-findable`) — are declared; looks, tuning and prose are not. A thing that can be clicked is not an intent: the click-target half of bodies is a claim (Performable) and refuses in every campaign.
- **Per-player and per-party conditions.** Default: a condition states its subject as a datum states its scope (`crates/dsl/src/state.rs`), with no default.
- **The gallery (spec-0039).** Each new surface owes its element: a `content/` file, a `run`, a condition at each of its three sites, a play of each `then` kind with its trial, a frame, a refusal probe for an unaccounted write, an entry with its condition, an exit a command acts on, and a refusal probe for a source that can power a reader.
- **The cost of one more proven world state.** Established by reading: an authored write is one more event of the dated region model, which bounds the distinct states a proof judges by the events a path carries, so its cost is that of one of the engine's own region writes at the same root. Measured once, on the gallery with phase timing, the same binary before and after one authored `fill` of air at a forced root: 121.1 s to the last phase before, 127.8 s after, the edit replay 92.4 s and 96.1 s; single runs, so the run-to-run spread, and with it whether the 6.7 s is the write's, is not established.

## Consequences

- `CLAUDE.md` changes when this record is Accepted: the Architecture line for ADR-0001, the first Forbidden-zones line, a Forbidden-zones line for signals, and the Methodology lines on hacks, on what a check guards, on emitted commands and on tiered testing.
- The prefab library's wired pieces are re-cut when step 5 lands: a piece keeps its trigger and its dispenser and loses what joins them.
- The status lines of ADR-0001 and ADR-0015, here and in the index, name this record when it is Accepted.
- The skill gains the free-content step and the play, and loses every stop on a finding that only reports. A question to a person stays a design question: names, frames, plays and trials are never asked about.
- The engine's rate of change is decoupled from a campaign's. A wish is met in the campaign the day it is had; the engine improves afterwards, by converting premises into derivations where it is worth it.

## Revisit triggers

- A proof passes a world that free content then falsifies on a server: the table row or the reading that let it through is corrected, and the procedure that produced it re-read.
- Trials are found flaky: the step kinds that may be performed are narrowed, never the trial re-run.
- Premises in a real campaign cluster on one unreadable form: reading is deepened for that form alone.
- Two campaigns state the same play or carry the same content: ADR-0015's second-campaign gate has fired, and the instrument of §4.7 is specified.
- The first measured one-place rebuild: §4.9 is held to that number.
- A campaign needs a mechanism only a signal can make: it is recorded against §4.5, which is a definition of the product and not a limit of the engine.

## Sources

- **Cited.** P. Cousot and R. Cousot, "Abstract interpretation: a unified lattice model for static analysis of programs", POPL 1977. J. M. Lucassen and D. K. Gifford, "Polymorphic effect systems", POPL 1988. B. Meyer, "Applying 'Design by Contract'", *IEEE Computer*, 1992. Frame conditions and the treatment of an unverified call as arbitrary change within its `modifies` clause: the practice of ESC/Java, Spec# and Dafny, cited as practice. Constraint- and search-based guarantees of level playability: G. Smith, J. Whitehead and M. Mateas, "Tanagra: reactive planning and constraint solving for mixed-initiative level design", 2011; A. M. Smith and M. Mateas, "Answer set programming for procedural content generation: a design space approach", 2011; J. Togelius, G. Yannakakis, K. Stanley and C. Browne, "Search-based procedural content generation: a taxonomy and survey", 2011; J. Dormans, "Adventures in level design: generating missions and spaces for action adventure games", 2010. Randomiser logic as declared access rules over opaque game code: the practice of the *A Link to the Past* randomiser and Archipelago, ideas only (ADR-0013).
- **Authored here.** The six-fact proof model; the three standings; the two-sided worst case; the play as a closed input alphabet with one description read by proof, trial and bot; the trial as the way a contract is held without a model of the game; redstone as entries and exits with a command between, and the refusal of any signal that could change a block. None of these is claimed from a source.
- **Unsupported, and named as such.** That no datapack tool interprets behaviour. The reading of a dragon egg's behaviour. That a reader keeps or reverts a state written with no signal, and that no command makes a dispenser dispense.
