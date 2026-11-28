# ADR-0041: A campaign carries its own functions inside what the proofs do not read, a craft check reports while story completability still refuses, and a round rebuilds only what it changed

- **Status**: Draft
- **Date**: 2026-11-28
- **Source**: the line's rate of production, judged unsustainable — a new piece of content takes weeks, the result still needs heavy rework, and almost every content wish needs an engine change first; the acceptable model is a line that runs unattended for a few days and hands back a campaign that needs little rework — and its correction: checking stays at compile time and is not moved to the bot, and the reachability proof is kept whole and keeps refusing. The engine tree at `d878f9528`, read; the diagnostics catalog at that revision, counted (§Measurements); the logs of one whole ladder over the town campaign, engine `6978117ff`, content `f2b277b10`, read (§Measurements).
- **Supersedes in part**: ADR-0001 (§1 names the sentences). Nothing of ADR-0003, ADR-0005, ADR-0006 or ADR-0011.
- **Depends on**: ADR-0040 (Proposed, on `refactor/pure-checks`, not in this tree) for §2's mechanism.

## Context

ADR-0001 put every command of a shipped delve behind the compiler and named its price in its own Consequences: "every new gameplay mechanic requires a DSL feature + compiler support before the LLM can use it. This is accepted — it is the safety property, not overhead." That price has been paid at every wish. The tree at `d878f9528` holds 134 spec documents, a format at `dsl_version` 0.89.0 and 538 diagnostic codes, of which 172 judge craft and taste and stop the line as a malformed document does (§Measurements, M2). One whole ladder over one town-sized campaign took 21 h 33 min of wall time and ended red (M1), and the engine has no way to rebuild less than the whole.

What the engine does well is prove, before any server runs, that every place a story needs can be reached and every story can be finished. That proof is the product's promise (ADR-0005) and nothing here weakens, bypasses or relocates it. The three decisions below are drawn around it: authored logic is admitted only where it cannot falsify the proof; the checks that stop refusing are the ones completability does not rest on; and the proof is made cheap enough to run every round.

## Decision

### 1. A campaign carries its own functions, confined to what the proofs do not read

**Today.** A campaign is six required stage documents, six optional ones and `l10n/` sidecars (`compiler::load`); every document is parsed with `deny_unknown_fields`, and no field of any of them holds a command. Every `.mcfunction` of the player tree is written by `compiler::emit` (`emit/functions.rs` for load, setup and tick; one emitter per object class beside it) to `datapack/data/<ns>/function/<name>.mcfunction`, where `<ns>` is the campaign id (`Plan::namespace`). Each emitted vanilla function is walked against the vendored Brigadier tree (`compiler::commands`, `data/commands-1.21.11.json`), which checks structure — roots, literals, arity, redirects, one-space separators, the `execute … run` tail re-walked from the root — and a short list of value bounds the handler keeps, and does not parse argument values. mecha re-validates the same lines in CI (ADR-0011). Over the finished tree the engine checks itself, feature-blind: the call graph is closed inside the campaign's namespace (`DW0497`), score reads are seeded (`DW0495`), a tick's chain stays under the game's limit (`DW0984`), generated names do not collide (`DW0361`). The one forbid list is over prefab bytes: `admit::audit` refuses a command block, a structure block, an NBT-bearing spawner and an embedded `Command` (`DW0731`). The nav, reach, light and hazard proofs read the world the compiler assembled and the writes its own verbs declare; they are sound because nothing else writes.

**What already exists for a world that changes.** The engine already proves a campaign whose world changes with its story, and §1 reuses that machinery and adds no second one.

- *A declared changed region.* A `world-edits` batch (`crates/dsl/src/world_edits.rs`, spec-0017) is an ordered list of edits over selected regions of one area: `fill`, `replace`, `carve`, `morph`, `scatter`, `plant`, `relight`, and `fragment`, which stamps any library prefab's cells at a frame-resolved position — and a prefab is whatever the piece pipeline makes (a grammar program, `delvec detail`, `delvec sculpt`, an imported schematic), admitted by the one audit (`DW0731`, ADR-0013). A batch declared `applied: by-effect` (spec-0134 §6) waits for the story: `compiler::edit` resolves it against the assembled world, judges its invariants and the light proof with it applied and without (`edit::replay`), and emits its coalesced writes as the function `edit_<batch>`, which the `apply-edits` effect calls. The compiler writes the placing; the author never does.
- *One region model, dated.* Every runtime write — a `set-block`, a fill, a gate, a batch's cells — is a region event with the step of the path that fires it (`compiler/plan/path/region.rs`: `effect_writes`, `dated_writes`, `edit_events`; `Plan::with_edit_writes`). A write the party is forced through is dated exactly, and every proof of a later leg reads the world with it. A write nobody has to cause is kept with its uncertainty: it may wall a cell, from the start, and may never floor or open one, the pointwise worst of fired and unfired, so the forced route cannot lean on it (`DW0546`) and no combination of optional writes is enumerated.
- *Story worlds.* Each branch path dates its own firings (`Plan::branch_gate_model`), and `compiler::flow` enumerates the coherent story worlds, searching elective acts under a stated bound and refusing a question it could not finish (`DW0927`: a bound hit is not a pass). The reach graph is built once per distinct world, memoised, under a ceiling its own world sets (`DW1042`); a world that moves a few cells takes from the node bank every node that read none of them.
- *A carry.* A teleport that takes the party out of its volume is a link every route proof reads, gated on the stage its trigger requires (spec-0083, `Plan::transit_teleports`, `DW0932`).
- *A cadence.* A `timed-gate` is a region proven per phase of a declared period (`DW0378`).

**Proposed.**

- A campaign directory may hold `functions/`, a tree of `.mcfunction` files written by the author. `delvec build` copies each, byte for byte, to `datapack/data/<ns>/function/authored/<path>.mcfunction`; `authored/` is reserved and no emitter writes under it. Files are enumerated in sorted path order.
- **An authored function decides when; the declaration says what the world becomes; the compiler places it.** An authored line may use only commands whose effect no proof reads: scores and tags of the author's own names, `storage` under the campaign's namespace, text and titles, boss bars, sound, particles, `execute` with its conditions and `store`, `function` and `schedule` inside the namespace, `return`. The list is an allowlist over the pinned tree's roots and their sub-paths, classified once and held in one table; an unclassified root is refused.
- **A declared change — an act — is an arbitrary world delta.** `acts[] {id, requires_flags?, forbids_flags?, requires_state?, effects[]}`, and among its effects `apply-edits` of a `by-effect` batch: the author states the contents of the changed region as a world-edits batch — carved, filled, or stamped whole from a prefab made for it — in the one way this pipeline describes blocks. A new block mechanic is therefore a batch and a prefab, and needs no engine change. The other world effects an act may hold are the existing ones (`set-block`, the fills, the gate verbs, `teleport`, the spawn and move verbs, `give-item`, `give-effect`).
- **The declared world and the real world agree by construction**, because `edit_<batch>` is emitted from the same resolved cells the proofs read. An act's batch may also be declared to revert: the replay holds the cells it replaced, and the compiler emits the inverse beside it.
- **Three joins.** *The story calls a function*: one effect, `run-function {function}`, legal at every effect root. *The world runs a function*: `world.functions.load[]` and `world.functions.tick[]`, appended to the load and tick tags after the engine's own. *A function moves the story and the world*: the compiler emits, under `<ns>:api/…`, one entry point per declared flag and datum (write it), per act (fire it) and per scripted objective (complete or fail it). An entry point establishes its own execution context and enforces its own gate, so a caller's `as` or `at` cannot move what an act writes, and a call made outside the declared gate does nothing.
- **Which world states are proven, and what bounds them.** An act enters the region model by the rule every write already takes, and how it is fired decides its date.
  - *An act the story is forced through* — it stands in the completion bundle of an objective, scripted or not, or of a quest — is dated at that step. Every proof of every later leg, on the critical path and on each branch path, reads the changed world: reach and route (`DW0311` and its family), the places a storyline needs, light where it refuses, the declared hazards. This is the case for a change the story then relies on: the bridge appears, and the next leg crosses it.
  - *An act the script may fire or not* is an unforced write inside its gate: it may wall from the moment its gate can hold and may never be leaned on. A story place that can be reached only through it is refused (`DW0546`); a route it can cut is refused as a route cut. To be relied on, a change is hung on an objective.
  - *An act that reverts or repeats* is either given a declared cadence and proven per phase as a timed gate is, or is unforced in both directions for as long as its gate admits it — neither wall nor floor to anything the story needs.
  - *A teleport or forced move in an act* is spec-0083's link when the act is forced, and is never leaned on otherwise, as a teleport outside a trigger is today.
  - **The count.** Forced acts add one dated world state each along a path: the states are linear in the acts on a path, summed over story worlds. Unforced acts add none, by the pointwise-worst rule. The exponent that remains is the one the engine already carries — story worlds, at worst two to the number of independent elective flags — and it is already bounded and refused past the bound, never truncated: the elective search's stated limit and `DW0927`, the reach ceiling and `DW1042`. An act adds a new term to neither; a campaign whose acts push a build past either is refused with the count, and the remedy is the author's — order the acts on the story, or gate them apart. Each added state is re-proved only where it differs: the node bank returns every node that read no changed cell, and a batch's light and invariants are judged over its own region.
- **An authored function is refused for three reasons.** *Validity*: a line the pinned command tree does not accept, by the same `CommandTree::validate_function` the emitter's own output passes; a call to a function no tree ships (`DW0497`, in both directions of the boundary); a chain over the game's limit (`DW0984`); a file that is not UTF-8 or carries a carriage return. *Danger*: `DW0731` stands unchanged, over every prefab a batch stamps as over any other; a function is written only into the campaign's own namespace. *Confinement*: a command outside the allowlist, or a line that names an engine objective or tag (`dw.*`, `dw_*`) other than through `api`. No craft rule is asked of an authored function.
- **A scripted objective is proven at compile time.** An objective may be declared `scripted`. It declares what every objective declares — its place (`at`, an anchor or a box at one; or `anywhere`, stated) and its gate in the DSL's own terms — and its `api` entry enforces both: it completes the objective only while the objective is open, its gate holds and the calling player stands in the place. Three things are then established before any server runs. *Reach*: the place is a target of the critical path like any objective's, under the same route proofs, in the world state of its step. *Attainability*: the gate enters the flow analysis as any objective's gate does (`DW0203`, `DW0879`). *Liveness*: the completing call exists in the closed authored call graph and is reachable from a root that runs while the objective is open, and every guard on the path from that root to the call is a term the compiler models — a flag, a declared datum, a body inside a declared box, a held item — read by a guard parser over a stated subset of `execute if|unless`; the parsed guards join the objective's gate.
- **The class that cannot be proven, and where it stands.** A guard that reads the author's private state — an objective of their own, NBT, a predicate, `random` — is outside what the compiler can decide. Such an objective is declared `proof: witness` in those words, carries a witness in the harness's step vocabulary (`harness/src/critical-path.ts`), and is **refused on any quest in the finale's dependency closure**. On optional content it is admitted, its place still proven reachable, and every build prints the count of witness-proven objectives against all objectives. The default — an undeclared scripted objective — is the compile-time proof, and one whose guards the parser cannot read is refused with the unread guard named.

**What stays outside, and what an author still cannot do without an engine change.**

- *World state that is not blocks.* The proofs read cells; they read a body only where the compiler placed it. A body that can stand in a route (any entity with collision, a vehicle, a mob that pushes), entity NBT and attributes, an item that changes how far a player gets (the reach graph's movement items, `DW1043`), a status effect that does, a game rule, the world border. An authored function may cause these only through the existing effects (`spawn-wave`, `spawn-npc`, the move verbs, `give-item`, `give-effect`, the vehicles), which the proofs already hold. A kind the effects do not have — a new creature behaviour, entity data the engine does not write, a new item mechanic — stays engine work.
- *They are not admitted "away from proven routes".* A script summons or alters relative to an entity or a context, the compiler cannot place the result, and "away from the route" would be the author's word with nothing checking it. The draft refuses it and puts the trade as an open question.
- *Blocks that act by themselves.* A batch may stamp any admitted block. What a stamped mechanism then does on a server by itself — redstone that moves blocks, a fluid that spreads, fire, growth — is not in the cells the proof read. The existing checks of that shape apply to a batch as to any world write (`DW0800`, `DW1047`, `DW1002`, the sculk family); whether they close the class is not established here.
- *A mandatory objective whose condition lives in private state*, as above.

What is freed: every block change a story wants, at any size, fired by any logic; and logic itself — counting, timing, sequencing, conditions over several things at once, per-player bookkeeping, and everything a player hears and reads.

**Which sentences of ADR-0001 stand.** Of the Decision's three sentences: "The LLM writes campaigns in a structured, schema-enforced JSON DSL" stands — the documents remain the artifact of record, the spine of a campaign, and the only way to say what the world is and becomes. "A deterministic compiler translates DSL into a loadable datapack" stands. "The LLM never emits raw mcfunction; every command in a shipped delve is compiler output" falls, both clauses; in its place, every command in a shipped delve is compiler output or a line of an authored function in the campaign's own namespace that passed validity, danger and confinement. Of the Context, "a single place where all game commands originate" falls for commands and stands for world effects; "syntax errors surface only at load time" is answered by the tree walk. Of the Consequences, the first three stand; "quest logic is analyzable as a graph at compile time" stands whole, which is what confinement and the scripted objective's contract are for. The fourth — a DSL feature per mechanic, "the safety property, not overhead" — falls for logic and stands for world effects. Its revisit clause ("None anticipated") has fired.

**Costs and risks.**

- *Determinism (ADR-0006).* Untouched: the copy is byte-for-byte and ordered, and the double-compile test covers `functions/` as it covers every input.
- *Machine completability (ADR-0005).* Kept at compile time for every mandatory objective. The cost is the guard parser, a new piece of the static layer with its own soundness obligation: a guard it misreads is a false proof. It reads a stated subset and refuses the rest.
- *The nav, reach, light and hazard proofs.* Whole, and run on every world state a declared change can produce, at the price counted above: one dated state per forced act per path, nothing per unforced act, under the bounds the engine already refuses at. M3 gives the town's figures; the cost of one added state is not measured.
- *A change the proof holds too conservatively.* The unforced rule refuses some worlds that would in fact play — a change that only ever opens. The remedy is to hang it on an objective, which is a constraint on how a story is written and is the price of not enumerating.
- *Command validation.* The tree walk does not parse argument values, and the pinned server drops whole a function with one unparseable line. The allowlist shrinks that surface, and the first server boot of the release ladder reads the load log and fails on a function the server refused, with functions loaded against functions shipped. That confirms; it is not the working check.
- *The allowlist is a judgement about vanilla.* Each admitted command path is established once against the pinned jar — that it writes nothing a proof reads — and recorded with its read site in `docs/reference/`. A wrong admission is a hole in the proof, which is why an unclassified root is refused.
- *Vanilla-first (ADR-0003).* Untouched.

**Alternatives.**

- *Authored functions write the world freely and the build reports which proofs went blind.* Refused: it moves the proof from the compiler to the bot, which walks the known route and proves nothing about the rest.
- *The script writes its own `setblock` and `fill`, and declares the result separately.* Loses: two descriptions of one change, and nothing but a running server can say they agree — an author does not know a coordinate, positions being the compiler's, solved from the seed, so authored writes are relative to an entity or a context and whether they produce the declared region is not decidable from the text. Verifying it means booting the pinned server inside every build and diffing the world, which moves the proof off compile time and makes a server a build dependency. Emitting the placing from the declaration needs no verification at all.
- *Acts confined to the existing single-effect vocabulary, without batches.* Loses: every new block mechanic would still wait for an engine verb, which is the cost this record exists to remove.
- *Confinement with no acts: authored functions never cause a world change.* Loses: logic that cannot open a door is decoration, and every conditional world change would still need a trigger kind in the engine.
- *Keep ADR-0001 and grow the DSL faster.* Loses on the record: it is the policy the Context measures.
- *A typed command document instead of text.* Loses: a second grammar mirroring Brigadier, checked by the same walk, in a form the authoring model knows less well.
- *Author code inside the compiler.* Refused by ADR-0018 §1.

### 2. A craft check reports; story completability refuses

**Today.** A diagnostic is a `DwCode` with an exit tier (`dsl::diagnostic`): validation exits 1, analysis 2, build 3; severity is chosen where it is raised, and only an error fails the run. Nothing distinguishes a rule that keeps a story finishable from one that judges how a room reads; both stop the build. In `compiler::emit` a judgement and the bytes are often produced by one call, so a check cannot simply be told not to stop.

**Proposed.**

- A code declares its **kind** in `dw_code!`, beside its exit tier, and `delvec codes` prints it: `Validity`, `Danger`, `Determinism`, `Engine` (the engine judging its own output, or a tool its own operation), `Completability`, `Craft`. A code cannot be added without answering, and M2 becomes a computation.
- **`Completability` refuses, as today, at every build.** It is the family the promise rests on: that every place a declared storyline needs — the main story's and every branch's — is reached, routed and stood on; that every objective, gate, press, fight and carry on such a line can be performed; and that the quest graph, each branch and each ending can complete. 74 codes by the reading of M2. None is weakened, and §1 adds to the family (confinement, the scripted objective's three proofs).
- **`Craft` reports.** A craft finding is printed as today and written to `validation/craft-report.json` with its binding counts; the run's exit status does not read it, and the staging gate states its counts without refusing on them. 172 codes by the reading of M2, listed there by family so that what stops refusing can be read.
- A craft refusal that today protects emission from an underivable input becomes ADR-0040's shape — the derivation produces what it can and records the shortfall, the check reports it — which is why ADR-0040 lands first: once no byte is written from a check's result, moving a check to a report cannot change the tree, and one test holds that.
- Craft quality is the author's review, at compile time and from the build's own products: the report, and the build's pictures against the references the campaign approved (`delvec render`; `tools/creator/refscore.py` ranks and never gates).
- This is a loosening, declared in those words, of the 172 craft codes and of no other.

**The player-protection family.** Twelve of the 172 judge harm a player cannot see or cannot avoid: `DW0891` (a killing volume with nothing showing it), `DW0322` (the reachable region runs off the world), `DW0342`, `DW0473` (an unavoidable killing trap or hit on the forced route), `DW0355` (a punishing beat whose grace cannot be beaten), `DW0388`, `DW0938` (a timed hazard or a blow that is not announced), `DW0478` (a respawn inside aggro range), `DW0943` (blinded beside a fatal drop), `DW0899`, `DW0958` (a firework or lightning on a posted body), `DW0998` (a shrieker that summons). Completability does not rest on them, so by the rule they report. **Recommended: they keep refusing**, as a seventh kind, `Protection`. They are compile-time proofs over the same reach graph; nothing else in the line can find them — a bot walks the proven route, and a picture does not show a volume — and the first person to meet one would be a player. It is put as an open question because it is an exception to the rule as ruled.

**Costs and risks.**

- *What only a refusal caught.* A craft finding the author's review passes over ships: a dark room, a line that overflows, a gate a player can walk round (`DW1011`, `DW1047`, `DW1063` — the story still completes, in an order the author did not mean).
- *The boundary.* Refuse-or-report now turns on one line, between `Completability` and `Craft`, and M2's reading of it is one reader's. A code filed as craft that a story's completion in fact rests on is a hole; the kind is reviewed per code when it is declared, and M2 names the ten the second reading moved.
- *Determinism, vanilla-first, command validation*: untouched.

**Alternatives.**

- *Every design check reports.* Refused: it relocates completability to the bot.
- *Keep every refusal, with a per-code waiver.* Loses: a second hatch on every gate, and each waiver a question to a person.
- *Delete the craft checks.* Loses the information the review reads.

### 3. A round rebuilds only what it changed; the two layers stay as ADR-0005 has them

ADR-0005 is not superseded. Its static layer is the working proof: every compile-time check runs on every build of every round, and a round is not done while one refuses. Its dynamic layer — PackTest and the bot — is the confirmation that the server agrees, run whole before a release, and never the place a proof is moved to.

**Today.** `delvec build` is whole: every pass runs over every document and the entire world on every invocation, 26 min 58 s for the town (M1). The one reuse across runs is the reach graph's node bank (`DELVEC_REACH_CACHE`), keyed on the executable's own hash and kept by default only for `delvec detail`. The dynamic ladder is whole too, and M1 is what it costs.

**Proposed.**

- *The static layer is made cheap, not smaller.* Each pass of `delvec build` is keyed by the hash of what it reads — the documents and prefab files it loads, the results of the passes before it, and the executable's own bytes, as the reach bank already is — and a pass whose key is unchanged takes its result, verdicts included, from `<campaign>/.out/`. A round that edits only `functions/` reads no world byte: assembly, light and reach are taken; the copy, the walk, confinement, the call graph and the flow analysis run. Every check has still answered for the tree that ships, either now or over identical inputs. A test holds a build taken from the store equal, file for file and verdict for verdict, to a cold one (as `tests/it/reach_cache.rs` does for the bank).
- *The dynamic layer runs whole before a release*, from a cold build. The staging gate admits a release only on that run.
- *Within a round, a dynamic run is optional and partial.* `manifest.json` records, per generated test and per story world, a hash of what it exercises; `delvec affected --since <manifest>` prints the tests and worlds whose hash moved, so the selection is handed and never typed. A partial run states its count against the whole and is not a pass of anything; no round depends on it.

**Costs and risks.**

- *Determinism.* A stored pass result is a new way for two builds of one input to differ, and a stored verdict a new way for a check not to have run. The agreement test and the cold build at release hold both; a difference is, by ADR-0006, a bug.
- *The server disagreeing late.* What only a server shows — a load refusal, a vanilla behaviour the model has wrong — surfaces at the release ladder, at M1's cost. That is the tiering ADR-0005 already states.

**Alternatives.**

- *The whole ladder every round.* Loses: M1.
- *Skip checks in a round and run them before release.* Refused: the compile-time proof is the working proof.
- *More machines.* The story-world rung ran two worlds at once because a world is the build's heap plus a server; hardware divides the constant.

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
| **All that refuse** | **366** | |
| Craft | **172** | reports |

With the recommendation on the protection family taken, 378 refuse and 160 report.

*Story completability, 74:* `DW0123` `DW0171` `DW0172` `DW0191` `DW0195` `DW0198` `DW0201` `DW0202` `DW0203` `DW0204` `DW0306` `DW0307` `DW0311` `DW0312` `DW0314` `DW0315` `DW0316` `DW0317` `DW0325` `DW0327` `DW0358` `DW0359` `DW0410` `DW0426` `DW0445` `DW0452` `DW0470` `DW0471` `DW0472` `DW0482` `DW0492` `DW0510` `DW0511` `DW0525` `DW0526` `DW0544` `DW0546` `DW0548` `DW0816` `DW0817` `DW0819` `DW0829` `DW0831` `DW0837` `DW0847` `DW0849` `DW0850` `DW0858` `DW0877` `DW0879` `DW0920` `DW0921` `DW0924` `DW0937` `DW0985` `DW0991` `DW1028` `DW1030` `DW1037` `DW1041` `DW1044` `DW1066` `DW1068` `DW1080` `DW1084` `DW1089` `DW1091` `DW1098` `DW1099` `DW1107` `DW1118` `DW1123` `DW1124` `DW1143`. Ten of these a first reading had filed as craft and a second, asking whether a story's completion rests on the rule, moved: `DW0359` `DW0511` `DW0816` `DW0817` `DW0819` `DW0829` `DW0831` `DW0850` `DW1030` `DW1044`.

*Craft, 172 — the codes that stop refusing, by family:*

| Family | Codes | |
|---|---|---|
| Player protection — unseen or unavoidable harm (recommended to keep refusing, §2) | 12 | `DW0322` `DW0342` `DW0355` `DW0388` `DW0473` `DW0478` `DW0891` `DW0899` `DW0938` `DW0943` `DW0958` `DW0998` |
| Light, sight and pictures | 20 | `DW0210` `DW0211` `DW0308` `DW0347` `DW0349` `DW0724` `DW0821` `DW0890` `DW0893` `DW0895` `DW0900` `DW0944` `DW0946` `DW0947` `DW0948` `DW0956` `DW0978` `DW0979` `DW1033` `DW1034` |
| Text, telling and guidance | 31 | `DW0187` `DW0188` `DW0330` `DW0331` `DW0429` `DW0512` `DW0860` `DW0861` `DW0862` `DW0863` `DW0909` `DW0910` `DW0912` `DW0961` `DW0981` `DW0982` `DW0983` `DW1016` `DW1017` `DW1031` `DW1032` `DW1045` `DW1049` `DW1051` `DW1053` `DW1054` `DW1055` `DW1056` `DW1060` `DW1085` `DW1137` |
| Encounter patterns and tuning | 27 | `DW0370` `DW0372` `DW0373` `DW0374` `DW0376` `DW0378` `DW0379` `DW0380` `DW0389` `DW0393` `DW0440` `DW0442` `DW0444` `DW0469` `DW0476` `DW0487` `DW0491` `DW0493` `DW0496` `DW0499` `DW0913` `DW0914` `DW0915` `DW0922` `DW0923` `DW0936` `DW0968` |
| Story coherence, cast and branches | 27 | `DW0120` `DW0132` `DW0197` `DW0351` `DW0460` `DW0461` `DW0462` `DW0463` `DW0466` `DW0467` `DW0480` `DW0481` `DW0483` `DW0484` `DW0485` `DW0846` `DW0866` `DW0867` `DW0868` `DW1025` `DW1026` `DW1029` `DW1079` `DW1104` `DW1111` `DW1112` `DW1140` |
| Declared and inert | 16 | `DW0454` `DW0501` `DW0502` `DW0522` `DW0523` `DW0527` `DW0540` `DW0901` `DW0949` `DW0950` `DW0954` `DW0986` `DW0992` `DW0994` `DW0995` `DW0997` |
| Bodies and click targets | 14 | `DW0350` `DW0422` `DW0450` `DW0451` `DW0453` `DW0489` `DW0542` `DW0878` `DW0896` `DW1024` `DW1038` `DW1103` `DW1110` `DW1113` |
| World-building craft | 22 | `DW0318` `DW0320` `DW0344` `DW0352` `DW0353` `DW0430` `DW0780` `DW0800` `DW0820` `DW0822` `DW0833` `DW0838` `DW0851` `DW0854` `DW0881` `DW0885` `DW0886` `DW0990` `DW1000` `DW1001` `DW1057` `DW1076` |
| A shut way got round | 3 | `DW1011` `DW1047` `DW1063` |

29 of the 246 rows on the two design sides mention "advisory" or "warning" — a count of mentions, not a reading of severity — so some of the 172 already only report. The assignment is a single reader's judgement over the opening of each row. The line between validity and completability no longer decides anything, both refuse; the line that decides is the one around the 172, and it is the one to re-read code by code when the kind is declared.

## Open questions

- **Does the player-protection family keep refusing?** Recommended yes (§2); the rule as ruled says it reports.
- **May a witness-proven scripted objective stand on the main line?** Recommended no (§1): it is refused in the finale's closure and admitted on optional content, counted.
- **Non-block state away from the story.** Recommended: an authored function never summons, alters or equips by itself, anywhere; such things stay declared effects, and a new kind stays engine work. The alternative — admit them where the author declares the story never goes — rests on a declaration nothing checks.
- **Blocks that act by themselves.** Whether the existing checks close the class of a stamped mechanism that moves blocks after it is placed, and what the hazard proofs read of a damaging block a batch lays, is not established.
- **The cost of one added world state.** Unmeasured (M3).
- **Is an `Engine` self-check a refusal?** This draft reads it as the engine's own validity. The ruling does not name it.
- **The allowlist's contents.** Each command path's admission is owed against the pinned jar; so is what the pinned server already withholds from a function by permission level. Neither is established here.
- **May an authored function read engine state directly** (an `if score` over a `dw.*` objective), or only declared flags and data through names `api` keeps stable?
- **The guard subset.** Which `execute` conditions the guard parser reads, and whether selector arguments (`@a[scores=…]`) are in it.
- **Authored tests.** Whether a campaign may carry PackTest functions for its own logic, in the validation tree only.
- **The promotion rule (ADR-0015).** Whether a pattern two campaigns write as authored functions is the trigger for a native surface, and what detects it.
- **The gallery (spec-0039).** What element binds `run-function`, `acts[]`, `scripted` and the `api` entries.
- **A released campaign's pin.** Whether the `api` names are part of what `dsl_version` numbers.

## Consequences

- Order of work: ADR-0040 lands; then §2 (the kind, the report, the gate); then §3's pass store, which every later round runs on; then §1 (the copy, the allowlist, acts over by-effect batches, the joins, the scripted objective's proofs). Each needs a spec; §1 changes the format and takes a `dsl_version`.
- `CLAUDE.md` changes with this record's acceptance: the Architecture line for ADR-0001, the first Forbidden-zones line, and the Methodology lines on hacks, on what a check does, on emitted commands and on tiered testing.
- ADR-0001's status line, here and in the index, names this record when it is Accepted.
- The skill's pages gain the authored-function step and lose every stop on a craft finding; every stop on validity and completability stays where it is.

## Revisit triggers

- A proof passes a world an authored function then falsifies on a server: the admitted command path that did it leaves the allowlist, and the admission procedure is re-read.
- A released campaign ships a defect a craft check had reported: that code's kind is re-read.
- Authored functions of two campaigns repeat one mechanism, or reach for one missing world effect: the promotion rule is applied.
- The first measured one-place rebuild: §3 is held to that number.
