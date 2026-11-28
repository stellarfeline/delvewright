# ADR-0041: A campaign carries its own functions, a design check reports and never refuses, and a round builds and tests only what it changed

- **Status**: Draft
- **Date**: 2026-11-28
- **Source**: a ruling on the line's rate of production — a new piece of content takes weeks, the result still needs heavy rework, and almost every content wish needs an engine change first; the acceptable model is a line that runs unattended for a few days and hands back a campaign that needs little rework. The engine tree at `d878f9528`, read; the diagnostics catalog at that revision, counted (§Measurements); the logs of one whole ladder over the town campaign, engine `6978117ff`, content `f2b277b10`, read (§Measurements).
- **Supersedes in part**: ADR-0001 (§1 below names the sentences). ADR-0005's "both green" for the static layer's design findings (§2). Nothing of ADR-0003, ADR-0006 or ADR-0011.
- **Depends on**: ADR-0040 (Proposed, on `refactor/pure-checks`, not in this tree) for §2's mechanism.

## Context

ADR-0001 put every command of a shipped delve behind the compiler and named its price in its own Consequences: "every new gameplay mechanic requires a DSL feature + compiler support before the LLM can use it. This is accepted — it is the safety property, not overhead." That price has been paid at every wish. The tree at `d878f9528` holds 134 spec documents, a format at `dsl_version` 0.89.0 and 538 diagnostic codes, 246 of which judge a design rather than the validity of an input (§Measurements, M2). One whole ladder over one town-sized campaign took 21 h 33 min of wall time and ended red (M1), and the engine has no way to rebuild or re-test less than the whole.

Three things are decided together because each is the others' cost: content logic the engine does not have to grow a surface for; checks that inform the author instead of stopping the line; and a round whose cost is proportional to what it changed.

## Decision

### 1. A campaign carries its own functions

**Today.** A campaign is six required stage documents, six optional ones and `l10n/` sidecars (`compiler::load`); every document is parsed with `deny_unknown_fields`, and no field of any of them holds a command. Every `.mcfunction` of the player tree is written by `compiler::emit` (`emit/functions.rs` for load, setup and tick; one emitter per object class beside it) to `datapack/data/<ns>/function/<name>.mcfunction`, where `<ns>` is the campaign id (`Plan::namespace`). Each emitted vanilla function is walked against the vendored Brigadier tree (`compiler::commands`, `data/commands-1.21.11.json`), which checks structure — roots, literals, arity, redirects, one-space separators — and a short list of value bounds the handler keeps (`snbt_range_error`, `forceload_area_error`, the message length), and does not parse argument values. mecha re-validates the same lines in CI (ADR-0011). Over the finished tree the engine then checks itself, feature-blind: the call graph is closed inside the campaign's namespace (`DW0497`), score reads are seeded (`DW0495`), a tick's chain stays under the game's limit (`DW0984`), generated names do not collide (`DW0361`). The one forbid list is over prefab bytes, not commands: `admit::audit` refuses a command block, a structure block, an NBT-bearing spawner and an embedded `Command` (`DW0731`), on the premise that no command reaches a delve except through the compiler.

**Proposed.**

- A campaign directory may hold `functions/`, a tree of `.mcfunction` files written by the author. `delvec build` copies each, byte for byte, to `datapack/data/<ns>/function/authored/<path>.mcfunction`; `authored/` is reserved, and no emitter writes under it. Files are enumerated in sorted path order; a file that is not UTF-8, carries a carriage return, or sits outside the tree is refused.
- An authored function is refused for exactly two reasons. **Validity**: a line the pinned command tree does not accept, by the same `CommandTree::validate_function` the emitter's own output passes; a `function <ns>:…` call that names no shipped function (`DW0497`, widened to both directions of the boundary); a chain over the game's limit (`DW0984`); a PackTest-only command (ADR-0003: the player tree is vanilla). **Danger**: `DW0731` stands unchanged over prefabs, and an authored function may be written only into the campaign's own namespace — never `minecraft`, never a tag of another pack — which the copy rule makes true by construction. No design rule is asked of an authored function.
- Three joins, each a general mechanism and not a verb. *The story calls a function*: one effect, `run-function {function}`, legal at every effect root. *The world runs a function*: `world.functions.load[]` and `world.functions.tick[]`, appended to the load and tick tags after the engine's own. *A function moves the story*: for every declared flag, datum and objective the compiler emits a named entry point under `<ns>:api/…` (set a flag, write a datum, complete or fail an objective), and those names are the stable interface an authored function calls. The engine's other function names stay private and may change at any release.
- An objective may be declared `scripted`: its completion is an authored function's call to its `api` entry. The quest graph treats it as a node whose completion the compiler does not derive.
- The build prints, per authored function, which world-changing roots it uses (`setblock`, `fill`, `clone`, `place`, `tp`, `summon`, `kill`, `data`, `scoreboard` over an engine objective — the list is the tree's roots, classified once), with the count of functions scanned and the count that write. This is the statement of what the world proofs did not see; it is a report.

**Which sentences of ADR-0001 stand.** Of the Decision's three sentences: "The LLM writes campaigns in a structured, schema-enforced JSON DSL" stands — the documents remain the artifact of record and the spine of a campaign. "A deterministic compiler translates DSL into a loadable datapack" stands. "The LLM never emits raw mcfunction; every command in a shipped delve is compiler output" falls, both clauses; in its place, every command in a shipped delve is compiler output or a line of an authored function in the campaign's own namespace that passed the validity and danger checks. Of the Context, "a single place where all game commands originate" falls; "syntax errors surface only at load time" is answered by the tree walk; "quest logic errors only in play" is accepted for authored logic, and play is how it is found (§2). Of the Consequences, the first three stand for what the compiler emits; the fourth — the cost of a DSL feature per mechanic, "the safety property, not overhead" — falls. Its revisit clause ("None anticipated") has fired.

**Costs and risks.**

- *Determinism (ADR-0006).* Untouched as stated: the copy is byte-for-byte and ordered, so the same campaign directory and seed give the same tree, and the double-compile test covers `functions/` as it covers every input. What the invariant never covered — what a running world does — is now partly the author's: an authored function may use `random`, `@r` or a `random_chance` predicate. The engine's own self-checks of that shape (`DW1127`, a pick among players with no rule) report on authored lines.
- *Machine completability (ADR-0005).* The compiler proves completion over state it derived; it cannot derive what an authored function does. A `scripted` objective is therefore proven only by the bot performing it on a server. The author supplies the objective's witness in the harness's existing step vocabulary (`harness/src/critical-path.ts`); the build exports it into `critical-path.json` like a derived step; a scripted objective with no witness is reported as unproven with its count, and the release gate (§3) is where that count must be zero. The harness already has the two outcomes this needs — an act it drives, and an act it cannot drive, which it skips by name (2 of 56 story worlds in M1).
- *The nav, reach, light and hazard proofs.* They read the world the compiler assembled and the writes its own verbs declare. A block, body or teleport an authored function produces is outside that model, so every such proof stays true of the modelled world only. The engine says which functions write (above); it does not model them. A campaign that moves its world by authored functions has traded those proofs for the bot's walk.
- *Command validation.* The tree walk was written to catch an emitter's mistakes, where argument values are built by code. For authored text it is weaker than it looks: a malformed selector, NBT or id passes it, and the pinned server drops whole a function with one unparseable line. The validity check therefore gains the game's own verdict: the first server boot of any ladder rung reads the load log and fails on a function the server refused to load, with the binding count of functions loaded against functions shipped.
- *Vanilla-first (ADR-0003).* Untouched: authored lines are vanilla commands checked against the pinned vanilla tree.
- *Compiler fixes no longer reach everything.* A defect in authored logic is fixed in that campaign only.

**Alternatives.**

- *Keep ADR-0001 and grow the DSL faster.* Loses on the record: it is the policy the Context measures.
- *A typed command document (commands as JSON) instead of text.* Loses: a second grammar mirroring Brigadier, checked by the same tree walk, in a form the authoring model knows less well than the game's own.
- *A separate author-owned datapack beside the engine's.* Loses: two packs share no names, so the closed-call-graph check and the `api` interface would cross a pack boundary and a load order.
- *Author code inside the compiler.* Refused by ADR-0018 §1 for determinism; nothing here reopens it.
- *Functions in any namespace.* Loses: an override of a `minecraft` function or tag is the injection ADR-0001 feared, and nothing the campaign needs requires it.

### 2. A design check reports; it never refuses

**Today.** A diagnostic is a `DwCode` with an exit tier (`dsl::diagnostic`): validation exits 1, analysis 2, build 3; severity (`Error` or `Warning`) is chosen where it is raised, and only an error fails the run. The staging gate (`tools/creator/staging-gate.py`) refuses a build that did not pass. Of 538 codes, 246 judge the design — 64 that a declared thing cannot be completed, reached or used, 182 that it plays or reads badly — and 29 of those 246 rows describe themselves as advisory or a warning (M2). In `compiler::emit` a judgement and the bytes are often produced by one call, so a check cannot simply be told not to stop.

**Proposed.**

- A code declares its **kind** in `dw_code!`, beside its exit tier: `Validity`, `Danger`, `Determinism`, `Design`, or `Engine` (the engine judging its own output or a tool its own operation). `delvec codes` prints it; the census of M2 becomes a computation, and a code cannot be added without answering.
- Only `Validity`, `Danger`, `Determinism` and `Engine` can fail a run. A `Design` finding is printed as today and written to `validation/design-report.json` with its binding counts; the run's exit status does not read it. The staging gate reads the report and states its counts; it does not refuse on them.
- A refusal that today protects emission from an underivable input — a wave with fewer cells than mobs, a walk with no route — becomes ADR-0040's shape: the derivation produces what it can, records the shortfall, and the check reports it. This is why ADR-0040 lands first: once no byte is written from a check's result, moving a check from refusing to reporting cannot change the tree, and one test holds that.
- Quality is the author's review of the result: the build's pictures against the references the campaign approved (`delvec render`, `tools/creator/refimg.py`, `refscore.py`, which ranks and never gates), the design report, and the bot playing as a player does. The skill's steps carry the report forward to the run's final report; nothing in it stops a step.
- This is a loosening, declared in those words: 246 checks, less the ones that already only warn, stop refusing.

**Costs and risks.**

- *Machine completability (ADR-0005).* Its static layer's completion findings stop being a gate; its dynamic layer does not. "Provably completable by machine" is carried by the bot finishing every story world at the release gate (§3), with the static findings beside it as a list.
- *What only a refusal caught.* A finding the bot cannot feel — it walks the proven path and does not wander — is caught by nobody if the author's review misses it: an unseen killing volume beside the route, a dark room off the path, text that overflows a window. Whether any such check stays a refusal is an open question below.
- *Determinism* and *vanilla-first*: untouched. *Command validation*: stays a refusal, being validity. *Nav and reach*: they compute as before; what changes is that their verdict informs.

**Alternatives.**

- *Keep refusing, with a per-code waiver the author can set.* Loses: a second hatch on every gate, and each waiver a question to a person.
- *Report everything, validity included.* Loses: a tree the pinned server drops parts of is not a build.
- *Delete the design checks.* Loses the information the review reads.

### 3. A round builds and tests what it changed; the whole ladder runs once, before a release

**Today.** `delvec build` is whole: every pass runs over every document and the entire world on every invocation. The one reuse across runs is the reach graph's node bank (`DELVEC_REACH_CACHE`), keyed on the executable's own hash and kept by default only for `delvec detail`. The ladder is whole too: the generated PackTest suite, the bot's critical path, the party run and one bot run per story world. A story world can be selected by hand (`DELVEWRIGHT_BRANCHES=world/37`). M1 is what that costs.

**Proposed.**

- *Build.* Each pass of `delvec build` is keyed by the hash of what it reads — the documents and prefab files it loads, the results of the passes before it, and the executable's own bytes, as the reach bank already is — and a pass whose key is unchanged takes its result from `<campaign>/.out/`. A round that edits only `functions/` reads no world byte: assembly, light and reach are taken, and the build is the copy and the tree walk. A test holds a build taken from the store equal, file for file, to a cold one (as `tests/it/reach_cache.rs` does for the bank).
- *Tests.* `manifest.json` records, per generated test and per story world, a hash of what it exercises: the functions it calls, closed over calls, and the structures and path steps it reads. `delvec affected --since <manifest>` prints the tests and the worlds whose hash moved. The selection is handed by the tool, never typed; the hand-typed variable remains as an explicit override that prints itself.
- *A partial run says it is partial.* Its report carries the binding count against the denominator — tests run of tests generated, worlds run of worlds planned — and is not a pass of the campaign.
- *The release gate.* Before a release the campaign is built cold and the whole ladder runs once. The staging gate admits a release only on that run, and it is where §1's unproven count and every story world's completion are required.

**Costs and risks.**

- *Determinism.* A stored pass result is a new way for two builds of one input to differ. The agreement test above and the cold build at release are what hold it; a difference between a stored and a cold build is, by ADR-0006, a bug.
- *A stale selection.* A test whose recorded reads miss something it depends on is not re-run when it should be. Nothing in a round catches that; the release ladder does, late, at the full cost of M1.
- *Machine completability.* Between releases the proof is partial by construction.

**Alternatives.**

- *The whole ladder every round.* Loses: M1.
- *More machines.* The story-world rung ran two worlds at once because a world is the build's heap plus a server; hardware divides the constant and leaves the growth with the number of story worlds.
- *No tests in a round, only a look build (ADR-0040 §3).* Loses the machine's verdict on the part just changed, which is the cheapest one to get.
- *Selection typed by the author.* Exists; loses as the default because a wrong selection passes silently.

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

Not measured: the wall time of each pass inside `delvec build` (the instrument exists — `DELVEC_PHASE_TIMING` — and that run did not set it), and a one-place rebuild, of which the logs hold none; by the reading above there is no path shorter than the whole build, so its cost today is the 26 min 58 s row, and that is a reading, not a run.

**M2 — the diagnostics by kind.** Instrument: `tools/lib/dwcatalog.catalog_rows()`, the catalog's one reader, at `d878f9528`: 538 rows over 154 pages, 0 detached. Cross-check: 538 distinct quoted `DW` literals under `crates/*/src`. Kinds assigned by one reading of the opening of each row, every row assigned once:

| Kind | Codes |
|---|---|
| Validity — the input is malformed, unresolved, unknown to the pinned game, or cannot be built as written | 243 |
| Danger — the injection forbid (`DW0731`, and `delvec schem`'s strip, `DW0700`) | 2 |
| Licence (`DW0741`) | 1 |
| Determinism | 0 |
| Engine — the engine's or a tool's check of itself | 46 |
| Design, completion — a declared thing cannot be completed, reached or used | 64 |
| Design, craft — it is buildable and plays or reads badly | 182 |

Determinism is held by tests and a CI job, not by a diagnostic. 29 of the 246 design rows mention "advisory" or "warning" — a count of mentions, not a reading of severity. The assignment is a single reader's judgement over truncated rows; §2's declared kind replaces it, and the boundary between validity and design is where it is least certain (a block the server drops, a mob vanilla will not let fight).

## Open questions

- **Does any design check stay a refusal?** The ruling's list is validity, danger and determinism. A finding the bot cannot feel has no second catcher. The record does not say whether such a check refuses at the release gate, at every build, or nowhere.
- **Is an `Engine` self-check a refusal?** This draft reads it as the engine's own validity. The ruling does not name it.
- **What is dangerous in a command?** The existing forbid list is over blocks. Whether some command roots are refused in an authored function, and what the pinned server already withholds from a function by permission level, is not established against the pinned jar.
- **May an authored function write the engine's own state directly** (its `dw.*` objectives and tags) or only through `api`? The first cannot be kept stable across engine releases.
- **Authored tests.** Whether a campaign may carry PackTest functions for its own logic, in the validation tree only.
- **The promotion rule (ADR-0015).** Whether a pattern that two campaigns write as authored functions is the trigger for a native surface, and what detects it.
- **The gallery (spec-0039).** What element binds `run-function`, `scripted` and the `api` entries, and whether the gallery carries authored functions.
- **The selection's unit.** Whether "what a test reads" can be recorded soundly for the bot's runs, whose reads are a server's; M1's 17 hours are there, and it is the least certain part of §3.
- **A released campaign's pin.** A campaign's authored functions call `api` names of the engine revision it pins; whether those names are part of what `dsl_version` numbers.

## Consequences

- Order of work: ADR-0040 lands; then §2 (the kind, the report, the gate); then §1 (the copy, the joins, the load-log rung); then §3. Each needs a spec; §1 changes the format and takes a `dsl_version`.
- `CLAUDE.md` changes with this record's acceptance: the Architecture line for ADR-0001, the first Forbidden-zones line, and the Methodology lines on hacks, on what a check does, on emitted commands and on tiered testing.
- ADR-0001's and ADR-0005's status lines, here and in the index, name this record when it is Accepted.
- The skill's pages gain the authored-function step, lose every stop on a design finding, and run the partial ladder per round.

## Revisit triggers

- A released campaign ships a defect a demoted check had reported: that check's kind is re-read.
- The release ladder reds on something no round's partial run selected, twice: the selection's unit is re-derived.
- Authored functions of two campaigns repeat one mechanism: the promotion rule is applied.
- The first measured one-place rebuild and partial ladder: §3's design is held to those numbers.
