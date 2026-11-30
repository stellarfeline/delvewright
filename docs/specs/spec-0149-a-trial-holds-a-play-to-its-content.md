# spec-0149: A trial holds a play to its content — the play is run, exactly as written, by one test body on the pinned game, from the state the build proved, on a server of its own; its verdict is kept against the premise's hash and the test's own bytes; and a premise is tried only by a green verdict at what the build holds now

- **Status**: Proposed
- **Depends on**: ADR-0041 (Draft), whose fourth step this is; spec-0147, whose play, premise, `validation/plays.json`, exported `play` step and staging seam it builds on and whose records it changes in one place (§16); spec-0144 and spec-0145, whose content, names and conditions a trial runs. Implementation starts once spec-0147 is on `main`.
- **Ground**: written against `main` at `640608cbb` (`dsl 0.91.0`), read for: `compiler/emit/packtest.rs` (`packtest_header`, `pin_dummy`, `settled_setup`, `settle_loads`), `compiler/emit/packtest/quest.rs` (`campaign_progression_baseline`, `emit_branch_campaign_packtest`, `quests_ending_tail`), `compiler/emit/packtest/economy.rs` (the two `dummy … use entity` templates), `compiler::solo`, `compiler::batchstate`, `compiler::chain` (`DW0984`), `compiler/plan/path/mod.rs` (`Step`), `compiler/plan/path/mock.rs`, `crates/delvec/src/outdir.rs` (`MANIFEST`, `DERIVED`, `DW0967`), `crates/delvec/src/detail.rs` (`REACH_BANK`, the `.out/` of a campaign), `crates/dsl/src/diagnostic.rs` (`ExitTier`), `crates/dsl/data/block-behaviour-1.21.11.tsv`, `crates/delvec/data/commands-1.21.11.json`, `crates/delvec/data/block-entities-1.21.11.tsv`, `validation/packtest-run.sh`, `validation/compose.yaml` (the `packtest` service), `validation/Dockerfile.toolserver`, `validation/world-save.sh`, `tools/lib/packtest-budget.sh`, `tools/lib/load-check.sh`, `tools/ci/check-written-world.py`, `tools/ci/check-trial-verdicts.py`, `docs/trials/`, `versions.toml`, `docs/reference/compiler.md` (the PackTest batch model, the campaign mechanism test, the worlds the build writes), `docs/reference/vehicles-animals-and-targets.md`, `docs/reference/fishing-buckets-and-cat-coats.md`, the `/new-delve` pages `references/init.md` and `references/ladder.md`; and against the plays branch at `2c5144f82` for spec-0147, `tools/creator/staging-gate.py` (`premise_is_tried`, `premise_refusals`), `harness/src/play.ts` and `docs/reference/authored-content.md` (the records of what a click reaches, what a step can change, and what the pinned server says at load); PackTest's own source at the revision §2 names; ADR-0041 §4.6, §4.9, §4.10, §4.11, §6 and §8.
- **What it is for**: a campaign says a creature scooped in the lower pond and poured in the upper one finishes a task. The build proves the party can reach both ponds holding a bucket, and takes the rest on the author's word. After this spec that word is tested: the engine writes one test from the play, a body does each input on the real game, and the campaign's creator is told green, or which input did not produce what the play said. A build whose plays have not all passed is not handed to a person.
- **Research**: what a test body can do is read from PackTest's own source and from records in `docs/reference/`; every rule states whether it is **[read]** (with the read site), **[authored]** (a decision of this spec) or **[unsupported]** (a statement about the pinned game or the pinned tooling that nothing read here establishes; §15 lists each with the round that owes its reading).
- **Numbers**: spec `0149`; `DW1164`, `DW1168`, `DW1169`, `DW1170`, `DW1177`, `DW1178`, six used (§13). `dsl_version` `0.94.0` and `critical-path.json` format `23` are returned unused: the documents gain no surface and the exported path does not move.
- **Non-goals**: the bot performing a play's steps (ADR-0041 step 7); the release comparison of the whole world against the model (ADR-0041 §4.9); frames and authored writes of the world (step 6); a trial with more than one body (ADR-0041 §6 F6); any model of what the pinned game does with an input; any change to what `delvec build` proves.

## 1. What a trial is, and what the word names **[authored, under ADR-0041 §4.6]**

A **trial** is one run of one play on the pinned game: a test the engine generates from the play, run by `delvec trial` on a server started for it alone, ending in one verdict that is recorded against the play's premise. A premise is **tried** when the record holds a green verdict for exactly what the build holds now (§8), and for no other reason. A trial is a test from one state. It is never a proof, and no output of the engine calls a tried premise proven (§12).

**In this repository a trial is a play's trial, and nothing else bears the name.** Measured at the ground revision with `git grep -i -w -c 'trial\|trials'`: 1,197 lines in 161 files hold the word, numbers to verify. Two named things bear it today, and each takes a name of its own in this feature (§17, round 3):

- **The authoring records** under `docs/trials/` (`trial-0001` to `trial-0003`: an authoring agent's run of the map pipeline judged against a rubric) and the gate that reads them become **studies**: `docs/studies/study-NNNN-<slug>.md` and `tools/ci/check-study-verdicts.py`, with every live reference moved (`.github/workflows/ci.yml`, `docs/reference/grammar.md`, `docs/reference/playtest-methodology.md`, `docs/reference/tools.md`, `tools/lib/mdtable.py`, `tools/tests/test_check_trial_verdicts.py`, `crates/delvec/tests/it/grammar_contract_check.rs`, the records' own text). Specs and ADRs are decision records and keep the word they were written with.
- **The bot's scripted deaths** — the `die-retry`, death-loop, crush and stake stages of `harness/` each call one death it stages a trial, and the run report lists them under `trials` (620 lines in 27 files under `harness/`, a number to verify) — become **death cases**: `cases` in the run report, in `harness/src`, in the readers of the report (`tools/creator/staging-gate.py`, `.github/workflows/ci.yml`) and on the pages that teach the report (`references/ladder.md`, `docs/reference/playtest-methodology.md`, `docs/reference/compiler.md`, `docs/reference/tools.md`).

The rule binds names: a path, a command, a key of a record, a heading and a defined term of a live document, a diagnostic's message. It does not bind the common noun in a record of a measurement ("three of three trials", a blind trial of translators), a campaign's own fiction (the fixture `keep-trial` and its `quest/trial`), a block of the game (`trial_spawner`) or an identifier local to a function. Criterion 16 enumerates what remains and justifies each.

## 2. The instrument: what a test body can do **[read, except where marked]**

The instrument is the one the PackTest ladder already uses: the toolserver image `versions.toml` pins (`[images.toolserver]`, by digest), which is the pinned 1.21.11 jar under Fabric with PackTest 2.4.0 (`[packtest]`, `packtest-2.4-mc1.21.11.jar`), started as the game's own test server. A trial adds no mod, no image and no second runner.

**Read site.** PackTest's repository (`misode/packtest`, MIT, already in `docs/ACKNOWLEDGEMENTS.md`) at commit `501ed33b326941c2edf62b09a8d154e688448426`, whose message is `v2.4.0 for 1.21.11` and whose `gradle.properties` states `mod_version=2.4.0` and `minecraft_version=1.21.11`: `README.md`, `commands/DummyCommand.java`, `commands/AssertCommand.java`, `dummy/Dummy.java`, `PackTestFunction.java`, `mixin/LogTestReporterMixin.java`, `mixin/GameTestServerMixin.java`, `mixin/PlayerListMixin.java`. The repository carries no tag for 2.4.0 (its tags pass from `v2.3.0` to `v2.5.0`), so **that the pinned jar is built from this commit is [unsupported]** (U1).

| What | What the source says | Site |
|---|---|---|
| A test's body | `# @dummy` spawns a fake player at the test's origin and makes it `@s` for every line; it is a `ServerPlayer` the server ticks | `PackTestFunction.run`, `Dummy.tick` |
| **Its game mode** | **survival**: `Dummy.create` calls `gameMode.changeGameModeForPlayer(GameType.SURVIVAL)` after the player is placed | `Dummy.create` |
| A line | each line of a test is one step of a sequence; consecutive lines run in one tick; an `await` line is retried every tick until it holds or the test's `@timeout` lapses; `await delay <time>` idles | `PackTestFunction.Step.register` |
| What fails a test | an `assert`, an `await` at timeout, or `fail`; nothing else — an ordinary command that errors is not caught as a failure | `PackTestFunction.Step.register` (only `GameTestAssertException` is rethrown) |
| **A failing line does not end the test** | the lines after a failing `assert` or `fail` run, in its tick and after an `await delay`; a later failing line replaces the failure reported; an `await` that does not hold in the tick after a failure ends the test with the failure already recorded | read by runs on the pinned image (`docs/reference/authored-content.md`, *what a trial's test body can do*); not in the source as read |
| What a failure prints | `<test id> failed on line <n>! <message>`, the message PackTest's own (`Expected …, got …` for a score) | `LogTestReporterMixin.onTestFailed`, `AssertCommand` |
| The exit status | the number of failed required tests plus the resources that failed to load; 1 when no test loaded | `GameTestServerMixin.onServerExit` |
| Where a test stands | at a random column inside the world border | `GameTestServerMixin.startTests`; read by runs: y = -59, a barrier under the origin, millions of blocks from a delve's layout (U9) |
| How many tests run | the server runs one test more than the pack ships, with no dummy; `Loaded <n> tests` counts the pack's, the summary (`All <n> required tests passed`) counts one more | read by runs |
| What the delve does to the body | the delve's own per-player functions act on it as on a joining player: the gallery's `join_place` moved it to the join point one tick after it spawned | read by runs (U9) |
| Directives | `@timeout` (default 100 ticks), `@skyaccess` (false places barrier blocks above the test), `@environment`, `@optional`, `@template` | `README.md`, `PackTestFunction.getTestData` |
| `dummy <d> use item` | `ServerPlayerGameMode.useItem` with the main hand's stack, then the off hand's, stopping at the first that consumes the action; no release of a held use exists | `DummyCommand.useItem` |
| `dummy <d> use block <pos> [<direction>]` | `ServerPlayerGameMode.useItemOn` with a hit at `<pos>` on the face `<direction>` (default `up`), the cell `BlockPos.containing(pos)`, main hand then off hand | `DummyCommand.useBlock` |
| `dummy <d> use entity <e> [<pos>]` | `Entity.interactAt` then `Player.interactOn`, main hand then off hand | `DummyCommand.useEntity` |
| `dummy <d> attack <e>` | `Player.attack` | `DummyCommand.attackEntity` |
| `dummy <d> mine <pos>` | `ServerPlayerGameMode.destroyBlock`: it breaks the block; nothing reaches `BlockBehaviour.attack` | `DummyCommand.mineBlock` |
| `dummy <d> sneak <bool>` | `setShiftKeyDown`; an error when already so | `DummyCommand.sneak` |
| `dummy <d> jump` | `jumpFromGround`; an error when the body is not on the ground | `DummyCommand.jump` |
| `dummy <d> drop [all]` | `drop` of the selected stack, one or all; an error when the hand is empty | `DummyCommand.dropMainhand` |
| `dummy <d> selectslot <1..9>` | selects a hotbar slot; an error when already selected | `DummyCommand.selectSlot` |
| Conditions of `assert` and `await` | `block`, `data`, `entity`, `items entity`, `items block`, `predicate`, `score`, `chat` | `AssertCommand.register` |

Three things follow, and each decides something below.

- **The inputs are the server's own functions, not packets.** A `dummy` command calls the function the packet handler calls (`useItem`, `useItemOn`, `interactOn`, `attack`), on a real `ServerPlayer`. What the packet handler asks before it — that the target is within reach — is not asked. The build proved the reach and the line of the click with no server (spec-0147 §5.3, `DW1162`); a trial performs the input at the target and does not prove the reach again.
- **A test body is not a delve's player until the test makes it one.** It is spawned in survival, and a delve is played in adventure. The jar reading the pond carry rests on (`docs/reference/fishing-buckets-and-cat-coats.md` §2: an adventure-mode player without `can_place_on` cannot pour a bucket) answers the other way for a survival body. So every trial puts its body in adventure and asserts it before the first step (§3), and a trial that could not is not a verdict (`DW1177`).
- **Three inputs of the alphabet have no command.** A strike on a block, the release of a held use, and a mount's jump (§4).

The test server is not the server a delve ships **[read: `docs/reference/authored-content.md`, *What the pinned server says at load*]**: it compiles every function at the owner's level and reads no `server.properties`. §12 says what that leaves unseen.

## 3. The generated test **[authored; the existing machinery named]**

`delvec build` writes, for every play, one **trial pack**: a datapack under `trials/<kebab>/` of the build tree, `<kebab>` the play's id without its `play/` prefix. It holds one PackTest test and its helper functions and nothing else. Every file is in `manifest.json`, is written in sorted order and is covered by the double compile (ADR-0006). `delvec build` starts no process to write it.

- **Generated from the play alone.** The generator (`compiler::trial`) reads the play, the performance the premise's hash is taken at (spec-0147 §7: the first on the critical path, or on the first story world's path that performs it), the path in front of that performance, and the world the dated region model holds there. It reads nothing the author wrote for the trial: there is nothing to write.
- **Nothing of a trial pack can shadow the delve.** Its functions and its test live in a namespace `compiler::reserved` holds for the engine, its scores on one objective under the engine's prefix (`dw.trial`), its tags under `dw_trial_`. A test asserts no path of any trial pack is a path of `datapack/`.
- **Every generated line is checked by the one walk** (`CommandTree::validate_function`), with PackTest's own roots (`assert`, `await`, `dummy`, `fail`) admitted as the PackTest suite's are. A helper function's chain is counted by `DW0984`.
- **The batch model does not apply.** A trial is alone on its server, so the rules that keep the PackTest suite's templates independent of each other (`compiler::batchstate`, `compiler::solo`, `DW0807`) judge `packtest-datapack/` and not `trials/`.

The test opens `# @dummy`, `# @skyaccess true` (so PackTest lays no barrier over it) and `# @timeout <T>`, and runs these phases in order. Each assertion belongs to exactly one phase, and the phase decides what its failure means (§6).

**The first failure is final.** A failing line does not end a PackTest test, and a later failure replaces the one reported (§2). So every check first sets a stop score of the pack to its own number when its condition fails, and is then asserted under that number; every other line, and every later check, runs only while the stop score is 0. The one failure line the log prints is then the first check that failed, and the line table (§8) names it.

1. **Load.** `await score #placed dw.sys matches 1`: the delve's own placement chain has finished on the server's real ticks (the signal `validation/world-save.sh` waits on). Then `gamerule minecraft:random_tick_speed 0` (§5).
2. **Establish `given`, with the engine's own functions.** One function of the pack, `establish`, puts the fresh server in the story state the walk holds in front of the play: the class the path selects, by the engine's class function, as the body; each objective step before the play by its `complete_` function, as the body, in path order, with a branch-scripted option's flags set in front of its talk; each trigger the path performs by its `trig_` function; each earlier `play` step by the `grant` spec-0147 §9 exports. This is what `pt_camp_run_<i>` writes today for a whole path (`emit/packtest/quest.rs`). The lines come from one function, `compiler::plan::path::establish(path, position)`, which the campaign mechanism test is moved onto; the PackTest suite's bytes do not change by the move. No baseline is written: the server is fresh and `setup` seeded it.
3. **Settle.** `await delay <S>t`, `S` the longest chain anything in the prefix scheduled — a `sequence`'s offsets, a planned walk, a cutscene's timeline — by the rule `quests_ending_tail` applies to an ending, asked of the prefix, plus the margin that rule uses. Then `gamemode adventure @s`.
4. **Hand over.** A kit arrived with the class function and a `give-item` with its bundle, both in phase 2. An item whose supply is a `collect` (spec-0147 §5.4 records the supply of each) is handed by `give`, as the document writes its stack, every component included, through the stack formatter the emitter uses. A stack a step of the play yields is never handed: the game gives it, or the trial is red. The off hand is emptied, because a `dummy` use tries the off hand after the main hand and every act of a play is made with the main hand (spec-0147 §2.3).
5. **Bind.** Before any input: the body is alive, in adventure, in no cutscene; every `given` term the exported step carries holds; every item a step names that no step yields is in the inventory; every cell the premise's `stands` member names holds the block state the build hashed. A failure here is `DW1177`: the state the build proved is not the state the server is in, which is the engine's defect and no verdict on the play.
6. **Not yet true.** The score the engine keeps the `then` condition by reads 0. A failure is `DW1170`: the condition holds before the first input, so the play is not what brings it about.
7. **Watch, and control** (§5).
8. **The steps**, in order (§4). Each step is made in a tick of its own. In front of each act its target is asserted present, one body or one cell (`DW1177` when not).
9. **The outcome.** A latch of the pack, run on every tick, reads the condition's score from the tick of the last step: it settles **held** on the first tick the score reads 1, and **lapsed** when `within` ticks pass first. The test awaits the latch and asserts it held. A stated `yields` of a performed step has a latch of its own, opened at its step. The latch reads the score the `when` objective reads and may read it a tick late (spec-0145 §3: a reader sees a value at most one tick old), so the window it holds a play to is `within` + 1 ticks; nothing is proven from `within` and nothing is loosened.
10. **Watch again** (§5).

`T` is the sum of what the phases declare: a load allowance the compiler computes from the placement chain it emitted, `S`, the control interval, each `wait`, one tick a step, `within` + 1 per latch, and a fixed margin. It is written in the plan (§8) and read by the ladder's one budget rule (`tools/lib/packtest-budget.sh`), never measured on a host.

## 4. Each of the fourteen kinds, on the pinned server **[authored; each command read in §2]**

A **performed** step is made by the test body with the command below. A **granted** step makes no input: its result is applied by command (spec-0147 §2.4), and the plan counts it.

| `do` | Performed as | Read or unsupported |
|---|---|---|
| `go` | `tp` of the body to the centre of the exported `stand`; mounted, `tp` of the vehicle. The route was proven (ADR-0041 §4.6) | read: a teleport of a mount carries its rider (`vehicles-animals-and-targets.md` §4 to §6, and its reading of `Entity.teleport`). **[read, U3]**: a body teleported into a pressure plate's or a tripwire's cell, or onto redstone ore, sets it from the next tick |
| `look` | `rotate @s facing` the target's point | read: `rotate` is a root of the pinned tree |
| `hold` | the stack is moved, whole, from the slot that holds it into the selected hotbar slot, and what was there into the slot it left, by `item replace … from`; the slot is found by `if items` | authored: the hand is set and the `held_item_slot` input is not made. A stack that is in no slot is `DW1168` at this step |
| `use-item` | the hand set as for `hold`; `dummy @s use item` | read |
| `use-item` with `for` | **not performable**: no command releases a held use | read (`DummyCommand`: no such subcommand) |
| `use-block` | the hand set, or an empty hotbar slot selected when `with` is absent; `dummy @s use block <point> <face>`, the point and the face those `compiler::click::meets` finds from the stance, the point moved into the target cell by the least that makes `BlockPos.containing` answer that cell | read |
| `strike-block` | **not performable**: `dummy … mine` breaks the block and nothing calls `BlockBehaviour.attack` | read |
| `use-body` | the hand set; `dummy @s use entity <selector>`, the exported selector narrowed to the one body nearest the stance | read; the two templates of `emit/packtest/economy.rs` make this input today |
| `strike-body` | the hand set; `dummy @s attack <selector>` | read. **[read, U6]**: a blow struck in the tick after the hand changed lands at about a fifth of its strength (an iron sword: 1.15 against 5.91 held 40 ticks) |
| `mount` | `dummy @s use entity <the vehicle>`; then the body is asserted riding that vehicle, `DW1168` when it is not | read |
| `dismount` | `dummy @s sneak true`, one tick, `dummy @s sneak false`; then the body is asserted on foot | read for the command. **[read, U4]**: the flag `sneak` sets unseats the rider of a boat, a saddled horse and a saddled pig one tick after it is set |
| `sneak` | `dummy @s sneak <held>` | read |
| `jump`, on foot | `dummy @s jump` | read. **[read, U3]**: a teleported body reads as on the ground and jumps, in the tick of the teleport and after; a teleport does not clear the flag, so a body teleported into open air jumps too |
| `jump`, between a `mount` and its `dismount` | **not performable**: the command is the body's own jump and refuses a body that is not on the ground | read |
| `drop` | the hand set; `dummy @s drop`, or `drop all` | read |
| `wait` | `await delay <ticks>t` | read |
| a granted `go` | the same teleport as a performed one | authored |
| a granted act | no input; its `yields` handed by `give`, every component included | authored |

- **Whether the game took an input is recorded, not judged.** Each `dummy` line is run under `execute store success` into a score of its own. An input the game did not consume is not a failure by itself: a play is held to its outcome. When the outcome does not follow, the test's closing assertions name, in step order, the first input the game did not take, so the failing line says which step did not produce its result (ADR-0041 §5, second wish). **[read, U2]**: the store reads 0 for a `dummy` line that errors, and the erroring line fails nothing.
- **A step no trial can perform is refused where it is written** (`DW1164`, §13): a performed `strike-block`, a performed `use-item` that states `for`, a `jump` between a `mount` and its `dismount`. A premise that can never be tried can never be staged, so the author is told at `delvec validate`, with the reason and the remedies: have the content answer an input a trial can make, or rest the claim on a condition the engine derives. Each of the three is an open capability gap, queued as a row of the findings ledger by the round that lands the code; each closes when an instrument can make the input, which step 7's performer is the first candidate for.
- **A play's test body is one body.** A trial of a play is a party of one.

## 5. What a trial asserts beyond the outcome: the watch **[authored; one reading owed]**

A play changes no cell as far as any proof reads (spec-0147 §4.3), and the build rests Reachable, Shut and Returnable on that. A trial holds it where the play stands.

- **The watched cells** are, for each step, the box that spans the step's stance (both cells of the body) and its target (the cell, the area's `tile`, or the cells the body's box meets), grown by two cells in every direction, less three classes, each counted in the plan with the box as denominator:
  - **an entry's own**: the target cell of a performed `use-block`, and the cells a `go` stands in or on, where the model's block there has that input in its `set_by` (`crates/dsl/data/block-behaviour-1.21.11.tsv`), with any face neighbour holding the same block id (a door's other half). The game changes these because the input sets them; the story reads them as conditions and no claim reads them before step 6;
  - **the engine's own**: every cell a write of the bundles that answer the play can lay — the completion bundle of the `when` objective and the bundle of the `when` trigger its `rests_on` names, by the dated region model's `effect_writes` — and every cell of a gate region a clock owns (`clocked` in `validation/gate-seal.json`);
  - **a block entity's**: every cell whose model block carries a block entity (`crates/delvec/data/block-entities-1.21.11.tsv`), because the comparison below reads a block entity's data and the game rewrites some of it on every tick.
- **The comparison is the server against itself.** In phase 7 each watched box is copied by `clone … strict` (a form the pinned tree holds) into a scratch volume: cells the build writes nothing to and no plan volume reaches, outside the loaded extent, forceloaded and cleared by the test. In phase 10 each watched cell is compared with its copy by `execute unless blocks <cell> <cell> <its copy> all`, one line a cell, so a failing line names the cell. No literal of the model is compared, so a place where the server and the model already differ by one of the classes `tools/ci/check-written-world.py` counts does not red a trial.
- **The control.** After the copy the test waits a control interval of 20 ticks and makes the same comparison before the first step. A cell that differs then changes with no input: the world is still moving where the play stands, or the copy does not hold still. That is `DW1177`, naming the cell: the trial cannot tell the play's change from the world's own.
- **Chance is held still.** Random ticks are off for the whole trial (phase 1). A mechanism that rests on one has no repeatable trial (ADR-0041 §6 F3), and with them on a crop beside a play would red its trial by turns.
- **After the outcome**, a watched cell that differs from its copy is `DW1169`, naming the first such cell, the step whose box holds it and the count of cells that differ. It is asked when the outcome held: a lapsed outcome is `DW1168`, and the first failure is final (§3), so its cells are not compared.
- **[read, U5]**: `clone … strict` lays its copy with no update and no scheduled tick: a strict copy of floating sand, floating water, a lit lever beside an unlit lamp, a lone half door and a chest held still in open air for 20 ticks where a plain copy did not, and a box of stone, a water pond and air compared equal to its strict copy at 0, 20 and 60 ticks.

## 6. Verdicts **[authored]**

A run of a trial ends in exactly one of three, decided by `delvec trial` from the server's exit status, the load check and the one failure line (§2), mapped through the plan's line table (§8) to a code, an arm and a step.

- **green**: the server loaded one test of one (its `Loaded 1 tests`; the summary counts one test more, §2), the load check is clean, the test passed. Every step was made, every stated `yields` was held in its window, the condition was false before the first step and held within the window after the last, and no watched cell changed.
- **red**: `DW1168`, `DW1169` or `DW1170`. The play, as written, did not do on the pinned game what it says. It is the campaign's.
- **not judged**: `DW1177` or `DW1178`. Nothing was learned about the play. It is the engine's or the machine's, it is never recorded as a verdict on the premise, and it is run again by the next `delvec trial`.

## 7. The command **[authored]**

```
delvec trial <campaign-dir> --build <build-tree> [--play <play/id>]… [--all] [--status] [--jobs <n>] [--engine <dir>] [--json]
```

- **What it takes.** The campaign directory, which is where the ledger lives (§8), and the tree `delvec build` wrote, which holds the trial packs and the plan. It reads no stage document and assembles no world: everything a trial needs was written by the build.
- **What it runs.** By default, every **due** trial: each play of the plan with no green and no red row at its current key (§8). `--all` runs every trial whatever the ledger holds; it is the cold run. `--play` narrows a run to the plays named. `--status` runs nothing and starts no process: it prints each premise's state from the plan and the ledger. `--jobs` runs that many trials side by side, one by default; each is a compose project of its own, so they share nothing.
- **How it runs one.** Through the ladder's own entry, `validation/packtest-run.sh`, which gains one argument, `--trial <kebab>`: the `packtest` service of `validation/compose.yaml` then mounts the shipped `datapack/` and `trials/<kebab>/` and nothing else — no PackTest suite and no creator overlay — in a fresh project with fresh volumes, with the bootstrap cache, the heap rule, the OOM watch, the budget (`tools/lib/packtest-budget.sh`, asked of the trial pack) and the load check (`tools/lib/load-check.sh`, asked of the two packs mounted) it already applies. One trial is one server: a second trial on the same server would start from whatever the first left in the world and in the content's own scores, which no engine function can reset. `delvec` starts that script and reads its log and its status; it is the first subcommand that starts a process, and `delvec build`, `validate` and every other verb start none, which a test holds by the binary's own source.
- **What it needs on the machine.** What step 10 of `/new-delve` already needs and `Init` already establishes: Docker with Compose v2, a shell, the engine tree (`--engine`, or `DELVEWRIGHT_ENGINE`; refused by name when neither names a tree that holds `validation/packtest-run.sh`), and `EULA=TRUE` in the environment, which is the owner's act and is never set by the tool. With one missing it starts nothing and says which (exit 1).
- **What it prints.** Before a run, per trial, the budget in seconds with its parts. After each, one row: the play, its verdict, and for a red or a not-judged run the code, the step as the document writes it, PackTest's own message and the path of the server log. Then `trial binding: P premise(s) — d due, k kept; ran r: g green, x red, n not judged; steps: s performed (by kind), q granted, a applied; cells: w compared of c in the boxes (e an entry's own, o the engine's own, b a block entity's); T s`, zeroes included, and last the `premises:` line of §9, written by the one function the build's line is written by.
- **Its exit status** is its own table, and it speaks of every premise of the build after the run, whatever the run was narrowed to: `0` every premise is tried; `2` a premise is red; `3` none is red and a trial was not judged; `4` none is red, none failed to be judged, and a premise is untried (a narrowed run, or `--status`); `1` the invocation or its inputs were refused before anything ran.

## 8. The plan, the ledger and the key **[authored]**

**The plan** is the build's: `validation/trial-plan.json`, in `manifest.json`, a function of the build's inputs and of nothing else.

```
{ "instrument": { "minecraft": "1.21.11", "server_jar_sha256": "…", "toolserver_image": "sha256:…", "packtest": "2.4.0" },
  "stated": N,
  "trials": [ { "play": "play/<kebab>", "premise": "<64 hex>", "pack": "trials/<kebab>", "test": "<id>",
                "trial_sha256": "<64 hex>", "key": "<64 hex>", "timeout_ticks": T,
                "at": { "path": "<critical | world k>", "position": i },
                "steps": [ { "do": …, "how": "performed" | "granted" | "applied", "by": "<the command form>" }, … ],
                "watch": { "cells": c, "compared": w, "entry": e, "engine": o, "block_entity": b },
                "lines": [ { "line": n, "phase": …, "code": "DW11xx", "arm": …, "step"?: j, "cell"?: [x, y, z] }, … ],
                "sha256": "<64 hex>" }, … ] }
```

- `instrument` is one table of constants in `compiler::trial`, held to `versions.toml` by a test and by `validation/check-versions.sh`, which gains that site. It names the pinned game and the pinned tooling by content, never by a tag.
- `trial_sha256` is the SHA-256 of the list, in path order, of every file of the pack with the SHA-256 of its bytes.
- **`key`** is the SHA-256 of the canonical form (`dsl::canonical`) of `{ premise, trial_sha256, instrument }`. It is what a verdict is a verdict of: the campaign's side of the trial (the premise of spec-0147 §7, unchanged), the test that was run, byte for byte, and the game and tooling it ran on. A generator that changes and writes the same test has changed nothing a trial ran. A step added to the story in front of the play moves the establishment, so it moves `trial_sha256` and the key, though the premise's hash stands: the state the play is tried from changed.
- `lines` maps each line of the test that can fail to what its failure means. It is how one failure line becomes a code, an arm and a step with no second reading of the test.
- `stated` and the rows agree with `validation/plays.json`, and a tree in which they do not is `DW1178`.

**The ledger** is the campaign's: `<campaign>/.out/trial-ledger.json`, beside the reach bank, under the directory nothing commits (`detail::REACH_BANK`). It is not a build output and no byte of the build tree depends on it.

```
{ "rows": [ { "play": "play/<kebab>", "premise": "<64 hex>", "key": "<64 hex>", "verdict": "green" | "red",
              "code"?: "DW11xx", "arm"?: …, "step"?: j, "message"?: "<PackTest's own words>",
              "instrument": { … as the run observed it … }, "delvec": "<version>",
              "measured": { "manifest_sha256": "…", "trial_sha256": "…", "log_sha256": "…" },
              "sha256": "<64 hex>" }, … ] }
```

- One row a play, the verdict of its last judged run; a later verdict replaces it. The server log of that run is kept beside the ledger, `<campaign>/.out/trial-runs/<kebab>/server.log`, and the row holds its hash.
- `instrument` is what the run observed — the image digest compose resolved, the jar's checksum as the bootstrap cache verified it — and a run whose observed instrument is not the plan's is `DW1178` and writes no row.
- The row carries no clock and no host name. It is written whole to a new file and moved into place.
- **It is not committed with the campaign.** A verdict is a measurement by one instrument on one machine of one build; a row in a repository would read as tried on a machine that ran nothing, and would go stale at every engine release. A fresh clone tries its plays, in the seconds to minutes a server start takes, and the run before a release tries every one cold whatever a ledger says (§10).
- **A row is stale when its key is not the plan's.** Nothing else makes it stale and nothing else keeps it current: an edit to the play, to a condition it names, to any file of `content/`, to a block where it stands (each through the premise), to the story in front of it or to the generator's output (through the test's bytes), or a move of a pin. A stale row says nothing; the next write of the ledger drops it.
- **One question, one answer.** "What is the state of this premise" is asked by the build's line, by `delvec trial` and by the staging gate. It is one comparison — the plan's key for the play against the ledger's row — and one function in `delvec` answers it. The staging gate reads the same two files and compares the same two strings; an agreement test asks both of one generated set of ledgers (criterion 13).

## 9. The states of a premise, and what each does **[authored]**

| State | When | `delvec build` | Staging (`tools/creator/staging-gate.py`) | A release |
|---|---|---|---|---|
| **tried** | a green row at the plan's key | counts it | admits | admits, on the cold run's row |
| **red** | a red row at the plan's key | counts it | refuses, naming the play, the code and the step | refuses |
| **untried** | no row at the plan's key | counts it | refuses, as spec-0147 §6 | refuses |

- A build may hold any number of premises in any state. **`delvec build` never refuses for a premise's state**, and no byte it writes depends on one: it reads the ledger only to print its last binding line, `premises: N stated — t tried, x red, u untried`, followed, when `x` or `u` is not zero, by `— staging refuses this build; a tried premise is tested from one state, not proven`, and when both are zero by `— each tested from one state, none proven`. With no play it prints `premises: 0 stated`.
- **The staging gate** hangs the body of `premise_is_tried` on §8's comparison. A red premise is a proof refusal like an untried one: it stands whatever the bot's run report says and is not asked under `--coverage-only`. `--stage-anyway` overrides both, printing each. The admission token's `proven.premises` gains the count of each state and the SHA-256 of the plan and of the ledger it read.
- **A not-judged run leaves the premise as it was**, which is untried unless an earlier green row is still current.

## 10. When a trial runs **[authored, under ADR-0041 §4.9 and the tiered testing rule]**

- **In a round**: after a build whose `premises:` line shows an untried premise, `delvec trial`. Only due trials run: one whose key did not move is kept and costs nothing. A round that edits no play, no condition, no file of `content/` and nothing in front of or under a play runs no trial.
- **A red trial is not run again at the same key.** The default run keeps a red row as it keeps a green one. An intermittent red is an under-specified test and a re-run is not a repair; what clears a red is a change, which moves the key. `--all` is the only run that ignores a row, and it is the cold run.
- **Before a release**: the whole ladder from a cold build runs `delvec trial --all` as its first rung on a server, in front of PackTest and the bot, and staging with no override after it.
- **In CI**: one job, `gallery trials`, on every pull request, a required status check: the gallery primary's plays tried cold and green, and each trial probe red with its code at its step (§14). No scheduled workflow runs a trial.
- **What one costs** is one start of the pinned server over the build, the test's own ticks, and nothing walked. ADR-0041 §4.6 says "seconds"; nothing measured that, and §16 corrects the sentence. The closing round measures it on the gallery and writes it down.

## 11. A red trial: what the author sees **[authored]**

The author is the agent that wrote the play, and the row speaks in the play's own terms: the play's id; the step by its index and as the document writes it (`steps/2: use-item minecraft:axolotl_bucket`); what was awaited (`condition/pip-in-the-upper-pond`, within 40 ticks of the last step); whether the game took each input; PackTest's own sentence; the path of the server log. It names no line of the generated test and no coordinate the author did not write, except a changed cell, which has no other name.

The remedies, in the message of the code:

- `DW1168`, the outcome or a yield did not follow: the content does not answer this input, so repair the content; or the steps are not what a player does, so restate them; or the window is short, so raise `within`, which is the designer's; or the step takes skill, luck or a creature's behaviour, so grant it where it has a result to apply (spec-0147 §2.4); or the mechanism cannot be tried, so rest the claim on a condition the engine derives.
- `DW1169`, a watched cell changed: something the play does reaches the world — move it, or make the change the story's own effect, which the engine dates and every later proof reads.
- `DW1170`, the condition already held: tighten the condition, or the `given`, until the play is what makes it true.

A trial is never repaired by running it again, by editing the ledger, or by `--stage-anyway`, and the creator's page says so in those words. Nothing about a trial is a question to a person.

## 12. Where this is unsound, stated plainly **[authored, under ADR-0041 §4.10]**

1. **A trial is a test from one state, never a proof.** It shows the play produces its outcome once, from the state the first performance is reached in, with one body. A mechanism that works there and fails after a half-finished attempt, in another order, at a later performance or with two members passes its trial. The bot's walk and the playtest meet those.
2. **The key does not cover the whole shipped datapack.** A change elsewhere in the story that leaves the play, its conditions, the content, its cells and its establishment as they were keeps the row. The row records the manifest it ran over, and the cold run before a release tries every play again.
3. **The inputs are the server's functions, not packets** (§2): the handler's own reach test is not exercised, and the hand is set by command.
4. **The test server is not the shipped server** (§2): functions compile at the owner's level, and what world settings it holds beside the shipped ones is not read. A body a play acts on that the test server does not stand is `DW1177`, never a silent pass.
5. **The watch sees a box, not the world, and its end, not its middle.** A cell outside the boxes, a cell that changed and changed back, a block entity's contents, an entry beside an entry, and every body are not compared. The release comparison of ADR-0041 §4.9 is what reads the whole world.
6. **Random ticks are off for a trial**, so a play that needs one is red, and one that a random tick would break is not seen broken.
7. **A granted step and an applied one are not judged at all**, by design; the plan and the binding line count them.
8. **The instrument's source is read at a commit no tag ties to the pinned jar** (U1), and each [unsupported] row of §15 stands until its reading is entered.

No output calls a tried premise proven: the build's line, `delvec trial`'s line, the gate's reasons, the admission token and the creator's page each say tried, tested from one state.

## 13. The codes

New, each asserted by a test and by a probe or a recorded log (§14):

| Code | Tier | Says | Quantifier | Judges (ADR-0041 §4.8) | Layer |
|---|---|---|---|---|---|
| `DW1164` | validation | a performed step no trial can perform: `strike-block`; `use-item` with `for`; `jump` between a `mount` and its `dismount` | every performed step of every play | a declared claim: it would rest on a premise nothing can hold | the compiler's own (a Rust test) |
| `DW1168` | `delvec trial`, exit 2 | the play did not do what it states: `then` did not hold in its window; a stated `yields` was not held in its window; a stack a step names is in no slot; a `mount` did not seat the body, or a `dismount` did not unseat it; the body died | the one play tried | a declared claim, on the running server | a campaign's content |
| `DW1169` | `delvec trial`, exit 2 | a watched cell changed that no input sets and no write of the engine reaches | every compared cell of the one play tried | a declared claim: the proofs read the play as changing no cell | a campaign's content |
| `DW1170` | `delvec trial`, exit 2 | the `then` condition held before the first step | the one play tried | a declared claim: the play is stated as what brings it about | a campaign's content |
| `DW1177` | `delvec trial`, exit 3 | the state the build proved was not established: a `given` term, a `stands` cell, an item, the body's mode, an act's target, or a cell that changes with no input where the play stands | every assertion of phases 5, 7 and 8 that precedes an input | the engine's own output | the compiler's output, on the running server |
| `DW1178` | `delvec trial`, exit 3; exit 1 for a tree refused before a run | the trial did not run as planned: a pack's files do not hash to the plan; the plan and `validation/plays.json` disagree; the instrument observed is not the plan's; the server refused a resource at load; the run ended with no verdict (no test loaded, a hang, out of heap) | the tree, and each run | the engine's or the tool's check of itself | the toolchain |

Widened, keeping its number, tier and kind: `DW0984` counts a trial pack's helper functions.

No code is added for an untried premise (spec-0147 §11) and none for a stale row: neither is a defect. No check of vanilla behaviour is added: a trial judges what one campaign's content decides, on a running server, and the readings of §15 are made once and recorded.

## 14. The gallery, the pages, the skill

**The gallery** **[authored, under spec-0039]**. This step adds no unit to `delvec schema --stage all`. What it owes is legibility and a live proof of every code.

- **The primary's plays are tried.** Every play spec-0147 §13 binds in the gallery primary has a trial pack, and the `gallery trials` job tries each cold and green. Between them they perform every kind §4 gives a command, on foot and mounted, and a granted `go` and a granted act.
- **One unit of spec-0147 changes state.** A performed `strike-block` is refused by `DW1164`, so the gallery primary can no longer hold one: the kind is refusal-proven by the probe `a-strike-no-trial-can-make`, and `use-item`'s `for` is bound on a granted step. `a-bow-held-and-loosed` and `a-jump-in-the-saddle` prove the other two arms.
- **Trial probes.** A probe in the gallery's form (`gallery/probes/<name>/probe.json`: the primary plus one declared edit) whose named code is a verdict of `delvec trial` is built, tried, and held to its code, its arm and its step by the `gallery trials` job:
  - `a-creature-poured-by-hand` (`DW1168`, at the pour): **the pond carry** of ADR-0041 §5 — scoop the creature with a water bucket through the answer box's window, go to the upper pond, use the bucket it came away in; `then` a condition over the creature in the upper pond's box. Its trial is red at the third step, the game not taking the input. **The jar reading still holds** (`docs/reference/fishing-buckets-and-cat-coats.md` §2: `BucketItem.use` refuses unless `Player.mayUseItemAt`, and a bucket a player fills carries no `can_place_on`), and it holds only for a body in adventure, which is why §3 puts the body there. Both repairs ADR-0041 names — a bucket carrying `can_place_on`, a pour by an authored function — are refused before step 6 (spec-0144 §5.2, §7), so in this step the pond carry is seen red and is not seen green; its green form is step 6's.
  - `a-yield-the-game-does-not-give` (`DW1168`, the yield arm).
  - `a-stick-dropped-on-a-plate-nobody-named` (`DW1169`): a `drop` of a stick, the body facing oak pressure plates two and three cells ahead that are no step's target. **[read, U8]**: the dropped stick powers the plates two and three cells ahead within 30 ticks. A wind charge's burst, which this probe was first written with, sets no lever in a delve (the gallery sets `mob_griefing false`; a charge thrown or summoned at a lever, a button and a trapdoor changed none).
  - `a-play-toward-what-already-holds` (`DW1170`).
- **`DW1177` and `DW1178` are proven on recorded logs**, since no edit of a campaign should be able to produce either: for each arm one server log, recorded once from a run on the pinned image over a scratch copy of a gallery trial pack with one named line perturbed, committed under `tools/tests/fixtures/trial-logs/` with its provenance (the perturbation, the instrument, the SHA-256 of the log), and read by the verdict reader's tests.

**The pages.** `docs/reference/compiler.md` gains the emission row of a trial pack, `validation/trial-plan.json`, the `premises:` line as §9 writes it, and `delvec trial` in the CLI contract with its exit table; each new code has its row on the page of the module that declares it (`docs/reference/delvec/compiler/trial.md`, `docs/reference/dsl/play.md` for `DW1164`). `docs/reference/authored-content.md` gains the creator-facing section — what a trial is, what the body does for each input and the three it cannot do, that a blow lands at the strength the hand has when it is struck, how to read a row, the remedies, that tried is not proven — and, as its record half, the table of §2 with its read site and every reading of §15. `docs/reference/tools.md` gains `delvec trial`, the `--trial` argument of `validation/packtest-run.sh`, the staging gate's three states, the `gallery trials` gate and the two renames of §1. `docs/reference/playtest-methodology.md` places trials in the ladder and takes the two renames. `validation/README.md` gains the trial run.

**The skill.** `/new-delve` gains mandatory steps, for the agent: in `references/quest-capabilities.md`, after the play move, build and run `delvec trial`, and treat a red as §11 says; in `references/ladder.md`, the trials as the first rung of step 10, the exit table, how a row is read, and the renamed death cases; in `references/when-red.md`, the six codes by symptom; in `references/hand-over.md`, the three states and the override. `Init` gains nothing: every tool a trial needs is one it already establishes.

## 15. What is read, what is unsupported, and who owes it

Read, with the site: every row of §2 (PackTest at `501ed33b3`); that `rotate`, `ride … dismount`, `clone … strict`, `tick` and the game rule `minecraft:random_tick_speed` are in the pinned command tree (`crates/delvec/data/commands-1.21.11.json`); that a teleport of a mount carries its rider and what `ride … dismount` leaves (`vehicles-animals-and-targets.md` §4 to §6, measured, and its jar reading of `Entity.teleport`); the bucket reading (`fishing-buckets-and-cat-coats.md` §2); what the test server is (`authored-content.md`); `#placed` as the signal of a finished load (`validation/world-save.sh`).

Unsupported, each owed by round 1 (§17) before anything rests on it, by a run on the pinned image or a reading of the pinned jar, recorded in `docs/reference/authored-content.md` with its site; a reading that disagrees is entered as read and the rule that rested on it changed in the same round:

- **U1** that the pinned `packtest-2.4-mc1.21.11.jar` behaves as the source read: settled per row of §2 a trial uses, by one run of each command form.
- **U2** that an ordinary command that errors does not fail a test, and that `execute store success` reads 0 for a `dummy` line that errors.
- **U3** that a teleported test body sets a `touch` block it stands in or on, and reads as on the ground for `jump`. Should either fail, that form joins `DW1164`'s arms: the kinds a trial performs are narrowed, never the trial re-run (ADR-0041, revisit).
- **U4** that the flag `dummy … sneak true` sets unseats a rider (§4 states what follows if not).
- **U5** that `clone … strict` lays a copy with no update and no scheduled tick, and that a copy in open air is at rest over the control interval.
- **U6** what strength the game gives a blow struck in the tick after the hand changed. Nothing is proven from it; the creator's page states what the reading finds.
- **U7** on which tick a test's first line runs relative to the delve's load, which the load allowance of §3 is computed from.
- **U8** that a wind charge's burst sets a lever (the `DW1169` probe).
- **U9** where the test server stands a test relative to a delve's sealed world: the source reads a random column inside the world border, and whether the border a delve's `setup` leaves can put a test's own structure inside the layout is not read. Should it, the control (§5) sees it in the boxes and nothing sees it outside them; the reading says which, and the suite shares the answer.

**Entered by round 1** (`docs/reference/authored-content.md`, *what a trial's test body can do*): nine of nine read, one of them against this spec. U1: the jar is pinned by SHA-1 and baked into the pinned image; nothing ties its bytes to `501ed33`, and its class set, mixin configuration and the two code commits after `v2.3.0` are the commit's; every command form a trial uses ran as read. U2 to U7 and U9 hold as stated, with what each measured. **U8 disagreed**: a wind charge's burst sets no lever in a delve, and the `DW1169` probe of §14 is a dropped stick on a pressure plate instead. Read beside them, each entered where it binds: a failing line does not end a PackTest test (§2, §3, §5); the server runs one test more than a pack ships (§2, §6); the delve's own functions act on the body as on a joining player (§2); and a body cannot be hurt in its first ticks (five ticks after spawning `kill` did nothing; at 125 it killed). The recorded logs of §14 are made from a hand-made scratch trial, one for every arm of `DW1168`, `DW1169`, `DW1170`, `DW1177` and `DW1178` but the out-of-heap arm, which no run could produce (a ceiling under the image's 1G initial heap stops the JVM before it starts, which is recorded as a server that never started).

## 16. What it changes in ADR-0041 and in spec-0147

**Corrected in ADR-0041, same branch**: the ledger is the campaign's `.out/trial-ledger.json` and not a file of the build tree (§4.6, §7), because a build tree is a function of its inputs and is rewritten by the next build; a verdict is keyed by the premise's hash, the generated test's bytes and the pinned instrument, where §4.6 wrote one hash of what the play reads; a trial's cost is one start of the pinned server, where §4.6 wrote "seconds". Both edits are on the line of §4.6 that spec-0147's branch also corrects, so the two corrections meet there when the branches are joined, and each is kept.

**Changed in spec-0147's records, one place**: `validation/plays.json` loses `tried` and `untried`. As written they are a count of trial verdicts inside a build output; a build's bytes may not depend on a record no input holds (ADR-0006), and a constant zero beside a ledger that says otherwise is a second authority. The gate already reads neither (spec-0147 §8). `stated`, the rows and their hashes are unchanged.

**Hung on spec-0147's seam**: `premise_is_tried` takes the build tree and the campaign beside the hash, since the plan is in one and the ledger in the other.

**Narrower than spec-0147 after this step, as a debt against ADR-0041 §4.6**: of its fourteen kinds, a performed `strike-block` is always refused, and so is a performed `use-item` held `for` ticks, until an instrument can make those inputs. The kinds stay in the format: the refusal is where an author learns the reason, and step 7's performer sends real packets.

**Not needed by this step and noted for step 7**: the exported `play` step carries a target and no face or point of the click. The generator computes both in the compiler from `compiler::click`; a performer outside the compiler will need them exported or will cast the ray itself.

## 17. The implementation cut

One feature branch, `feature/trials`, synced once spec-0147 is on `main`; each round keeps its own branch and enters by a local merge. Rounds 1, 2 and 3 share no file and run together. Round 4 needs 1 and 2. Round 5 needs 3 and 4. Round 6 is last.

1. **The instrument.** `validation/packtest-run.sh --trial`, the `packtest` service's mounts, the budget and the load check asked of the packs mounted; U1 to U9 read into `docs/reference/authored-content.md`; the recorded logs of §14, from a hand-made scratch pack that is not kept. Files: `validation/packtest-run.sh`, `validation/compose.yaml`, `tools/lib/packtest-budget.sh`, `tools/lib/load-check.sh`, `tools/ci/check-compose-isolation.py` if the service moves, `docs/reference/authored-content.md`, `tools/tests/fixtures/trial-logs/`. Proof: the PackTest ladder over the gallery is unchanged in its counts with no `--trial`; a scratch pack's one test runs alone with `--trial`, the load check printing 1 test of 1; a body left in survival pours the bucket and a body in adventure does not, both recorded; each U with its site or its run.
2. **The generator.** `compiler::trial`: the table of what performs each kind, `DW1164`, the trial pack, the watch, the latches, `validation/trial-plan.json`, the instrument table and its lockstep with `versions.toml`, the key; `plan::path::establish`, with the campaign mechanism test moved onto it; `validation/plays.json` without its two counts. Files: `crates/delvec/src/compiler/trial/`, `crates/delvec/src/compiler/plan/path/`, `crates/delvec/src/compiler/emit/packtest/quest.rs`, `crates/dsl/src/play.rs`, `validation/check-versions.sh`. Proof: the PackTest suite of every fixture family byte-identical before and after the move; per kind, the emitted lines against §4; the double compile over a tree with trial packs; the key's perturbations of criterion 6; every generated line through the one walk.
3. **The names.** The two renames of §1, each a scripted replacement that asserts its match count, and the enumeration of what remains. Files: `docs/trials/` to `docs/studies/`, `tools/ci/check-trial-verdicts.py` and its test, `.github/workflows/ci.yml`, `harness/src`, `harness/test`, the report's readers, and the live pages §1 lists. Proof: `harness`'s tests and type check green; the gate green under its new name and red on its own planted case; the counts in the commit body.
4. **The command, the ledger and the gate.** `delvec trial` with its selection of due trials, its runner, the verdict reader over the plan's line table, the ledger, the `premises:` line in the build and in the command, `--status`; the body of the staging gate's seam, the red refusal, `proven.premises`. Files: `crates/delvec/src/trial/`, `crates/delvec/src/main.rs`, `tools/creator/staging-gate.py`, `tools/tests/test_staging_gate_premises.py`. Proof: the reader over every recorded log of round 1, each arm named; the ledger's states against generated cases, in `delvec` and in the gate, equal for every case; the exit table; a build's tree byte-identical with the ledger absent, green and red.
5. **The gallery, the job and the pages.** The trial probes and the three `DW1164` probes, `tools/ci/check-gallery-trials.py` and the `gallery trials` job with its required context, the reference pages, the skill pages. Files: `gallery/probes/`, `gallery/quests.json` where a play must change, `tools/ci/`, `.github/workflows/ci.yml`, `.github/required-status-checks.txt`, `docs/reference/`, `.claude/skills/delvewright/skills/new-delve/`. Proof: the job green on the branch, its binding line in the commit body; `check-gallery-coverage.py`, `check-dw-codes.py`, `check-diagnostic-messages.py`, `check-skill-page.py`, `check-reference-versions.py` and `check-required-contexts.py` green.
6. **Closing.** On the assembled branch, before the pull request opens: the whole test suite with `--no-fail-fast`; the gallery ladder (the baseline regenerated once, every row attributed; coverage; PackTest); `gallery trials`; both bot ladders, the gallery bot and the gallery party bot; the view jobs; ADR-0041's corrected lines re-read against what was built. Proof: each green on one revision, named; the measurements below written into the closing commit body.

## Acceptance criteria

Checked against `640608cbb`: none holds there, and each is what implementation owes. Each states what it binds to.

1. **The instrument is read.** `docs/reference/authored-content.md` holds every row of §2 with its site and, for U1 to U9, the reading or the run that settled each. Binds to nine readings, the count stated with those entered as read and those that disagreed.
2. **Every kind has one answer.** A test enumerates the step kinds from `delvec schema --stage all`, crosses them with on foot and mounted and, for `use-item`, with and without `for`, and asks `compiler::trial` of each case: exactly one of a command form or `DW1164`. It prints the cases, those performed and those refused, the first equal to the sum of the other two. Binds to fourteen kinds.
3. **A step no trial can perform is refused where it is written.** Each arm of `DW1164` is raised at `/content/plays/<i>/steps/<j>` by `delvec validate`, and is silent on the same step granted, where the kind may be granted, and on the repaired document. Binds to the arms the readings of U3 leave, at least three, each named in the test.
4. **A play has a trial pack.** In the gallery build the packs under `trials/`, the rows of `validation/trial-plan.json` and the plays `validation/plays.json` states are equal in number, not zero; each pack's files hash to its `trial_sha256`; no path of a pack is a path of `datapack/`; every line passes the one walk; two builds write the same bytes. Binds to every gallery play, the count printed.
5. **No play, no change.** A campaign that declares no play builds a tree that differs from the same campaign built at the feature's merge base only by `validation/trial-plan.json`, which states zero and holds no row; by `validation/plays.json`, which loses two keys; and by the manifest's hashes of those files and its code list's six new codes. Binds to every fixture campaign whose documents are equal at the two revisions, the count printed beside those excluded and why; a recorded measurement.
6. **The key is what was tried.** For a gallery play: each of the four perturbations of spec-0147's criterion 8 moves the premise and the key; an objective added to the path in front of the play moves `trial_sha256` and the key and leaves the premise; an objective added after it moves none of the three; a changed pin in the instrument table moves every key. Binds to six perturbations, each named.
7. **The body is a delve's player.** Every generated test puts its body in adventure and asserts it before its first input, and a recorded pair of runs on the pinned image shows what the assertion is for: the pond carry's pour by a body left in survival places the creature, and by a body in adventure does not. Binds to every gallery trial pack, the count printed, and to the one recorded pair.
8. **The gallery's plays are tried.** `delvec trial gallery --build <tree> --all` exits 0; the ledger holds a green row at the plan's key for every play; the binding line counts every kind §4 gives a command at least once, on foot and mounted, and a granted `go` and a granted act. Binds to every gallery play and to the performable forms, both counts printed, neither zero.
9. **The pond carry is red, for the reason read.** The trial of `a-creature-poured-by-hand` exits 2 with `DW1168` at the pour step, its row saying the game did not take that input; a second `delvec trial` with nothing changed starts no server and exits 2; with the play's `within` changed the trial runs again. Binds to one probe and three runs.
10. **The watch.** Every gallery trial's plan states its box, its three excluded classes and a count compared that is not zero; `a-stick-dropped-on-a-plate-nobody-named` is `DW1169` naming the plate's cell; the same play with the plates replaced by stone is green. Binds to every gallery trial and to one probe in both directions.
11. **Not yet true.** `a-play-toward-what-already-holds` is `DW1170`. Binds to one probe.
12. **The verdict reader.** From the recorded logs: each arm of `DW1168`, `DW1169`, `DW1170`, `DW1177` and `DW1178` is classed with its code, its arm and its step; a log with no failure line and a status that is not zero is `DW1178`, never green; a log that loaded no test is `DW1178`. Binds to every arm §13 lists, the count printed.
13. **One answer to "is it tried".** A generated set of plan and ledger pairs — no row, a green row at the key, a red row at the key, a green row at another key, a row whose own hash does not hold, an unreadable ledger — is asked of `delvec trial --status` and of `staging-gate.py`, and the two agree on every case; the gate refuses the red case naming the code and the step, admits the green one writing `proven.premises`, and under `--stage-anyway` prints one `OVERRODE` line a premise. Binds to six cases and two consumers.
14. **The build is outside all of it.** `delvec build` of the gallery with the ledger absent, all green and one red writes three trees with one `manifest.json`, and prints three different `premises:` lines; no source file reachable from `build`, `validate` or `analyze` starts a process. Binds to three builds.
15. **The exit table.** One run for each of `0`, `1`, `2`, `3` and `4`, the `3` from a recorded not-judged log replayed through the reader. Binds to five statuses.
16. **The names.** No path, no command, no key of the run report and no heading of a live document under `docs/reference/`, the skill pages or the READMEs holds `trial` for anything but a play's trial; every remaining line under those roots that holds the word is listed in the round's commit body with the reason it stays. Binds to the lines `git grep -i -w 'trial\|trials'` finds under those roots, the count stated before and after.
17. **CI.** `gallery trials` is a job of `ci.yml` and a line of `.github/required-status-checks.txt`, and `check-required-contexts.py` is green. Binds to one job.
18. **The pages.** The pages state what §14 lists; `check-dw-codes.py`, `check-diagnostic-messages.py`, `check-gallery-coverage.py`, `check-skill-page.py` and `check-reference-versions.py` are green.

## Measurements this spec states

Written into the commit bodies that land the implementation: the wall time of one gallery trial from the server's start to its verdict, with the test's own ticks beside it, and of `gallery trials` whole; the gallery's `trial binding:` and `premises:` lines; the match counts of the two renames and the count criterion 16 leaves; the count of fixtures criterion 5 binds to; the nine readings, with those that disagreed.
