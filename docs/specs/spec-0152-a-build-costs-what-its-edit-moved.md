# spec-0152: A build costs what its edit moved — a world's fingerprint is its sections', a small derivation is kept, a batch's world is judged where a body can stand in it, checks handed the same facts run side by side, a story state's world is encoded as its difference, and a build states what it spent

- **Status**: Proposed
- **Depends on**: spec-0151 (the bench, the store, `--look`, `--cold`), ADR-0040, ADR-0041 §4.9, ADR-0037 (the section store, the one resident budget), ADR-0006.
- **Ground**: written against `60c60e893712c91b9be76b40706915e9f518c152`. Every statement about the tree is true at that revision. The town is `campaigns/foot-of-the-mountain` of the content repository at `ce2f5d49d186702863ab79ab039556d50f9ebca2`, built with that revision's `prefabs/`.
- **What it is for**: a creator iterating on a whole map. At the ground a cold build of the town takes 39 minutes, a build that changes nothing takes 12, one changed line of dialogue takes 16 and one changed block takes as long as the cold build. After this spec a cold build of the town takes at most 18 minutes, a build that changes nothing at most 3, a line of dialogue at most 5½, and the engine prints what each build spent and on what.
- **Research**: `docs/reference/keyed-proofs.md`. Every rule below is marked **[cited]** (that page, the constitution, an ADR or a spec) or **[authored]** (a decision of this spec). One line of that page is reversed here and is corrected with the round that builds it: "a scheduler that runs checks side by side" is listed there as not taken; §7 takes it.
- **Numbers**: spec `0152`. The implementation needs no ADR, no DW code and no `dsl_version`: no diagnostic is added, no document surface moves. The store's own format mark moves, which is the store's.
- **Non-goals**: a reach closure recomputed from a cell difference, and a light model that relights a difference (§12 names what each would buy); a store shared between machines; a verdict of PackTest or of the bot kept finer than the whole tree; any change to a byte of the player tree or of the proving tree.

## 1. The measured build

**Instrument.** Release `delvec` built from a fresh target directory at the ground (`cargo build --release --locked -p delvec`, exit 0; sha256 `1b7a2ca352de29c9329e49f2d3a5f701c8dd0a4d7b6a9255dee55c1fcdd6127f`), on one host of 32 cores with nothing else running (load at start 0.00). Each build ran under GNU `time -v` with `DELVEC_PHASE_TIMING` set, and a loop read `VmRSS` from `/proc/<pid>/status` once a second beside it. A phase's wall and CPU are the differences of the stamps at its two marks; its check seconds are the sum of the `check … ran in N ms` marks inside it; its peak is the largest sample between its marks. Two readings that share no configuration agree on every row: the wall of GNU `time` against the last stamp (2,365.8 s against 2,364.5 s cold; 739.0 s against 738.6 s with no edit), and its maximum resident set against the largest sample (11,434,164 kB against 11.43 GB; 4,848,188 kB against 4.85 GB).

**The builds of the town.** The first three are measured here, each from the store the one before it left; the last row is spec-0151's closing measurement (release `delvec` at `2ff211178`, the same host), not run again:

| Build | Wall | Peak RSS | Checks ran |
|---|---|---|---|
| Cold (`--cold`) | 2,364.5 s (39:24) | 11.43 GB | 130 of 130 runs, 1,832.8 s |
| No edit | 738.6 s (12:19) | 4.85 GB | 0 of 130 |
| One line of dialogue (`dlg.hedda.hedda-morning.opt.0.label` and its sidecar row) | 958.5 s (15:59) | 5.62 GB | 27 of 130, 233.9 s |
| Look; one enclosed block | 578.3 s; 2,345.0 s | 4.04 GB; 9.32 GB | none; 86 of 130 |

The 50 document checks of `delvec validate` and `delvec analyze` run in every build beside these and are not on the store: 22.0 s cold, 21.5 s with no edit. *As built:* with them, a cold build runs 180 check runs (130 on the store and 50 document runs), and the stamped log holds 180 `check … ran` marks; from §10 on, the document runs are on the store and the ledger counts 180.

**Where a cold build of the town spends 2,364.5 s** (12,471.8 CPU seconds, 5.27 cores of 32 on the mean):

| Phase | Wall | Share | Cores | In checks | Peak RSS |
|---|---|---|---|---|---|
| Load, parse, validate, analyse, plan | 23.6 s | 1.0% | 1.0 | 22.1 s | 0.39 GB |
| Assemble; the pristine world judged | 25.0 s | 1.1% | 1.3 | 11.5 s | 2.77 GB |
| Edit replay, six batches | 593.4 s | 25.1% | 5.7 | 565.2 s | 6.20 GB |
| Judged columns, cost | 5.8 s | 0.2% | 1.0 | 0 | 4.08 GB |
| The frames closure (`mayhold::closure_of`) | 332.8 s | 14.1% | 1.0 | 0 | 4.30 GB |
| Holders, relight, stances, links, seats, population | 51.3 s | 2.2% | 1.0 | 15.4 s | 5.17 GB |
| Assemblies, blockout battery | 132.7 s | 5.6% | 14.4 | 132.8 s | 4.25 GB |
| World checks before the shut ways | 65.0 s | 2.7% | 11.2 | 64.2 s | 5.87 GB |
| Shut ways learned, stake, pacing | 269.3 s | 11.4% | 6.0 | 269.3 s | 8.75 GB |
| Routes, story worlds, exported paths, lanes | 139.3 s | 5.9% | 11.8 | 136.3 s | 7.67 GB |
| Guidance, emission, the first tree checks | 128.8 s | 5.4% | 6.1 | 55.4 s | 8.00 GB |
| Render plan and review worlds | 322.8 s | 13.7% | 5.2 | 322.8 s | 10.16 GB |
| The remaining tree checks | 260.0 s | 11.0% | 1.0 | 259.8 s | 11.43 GB |
| Write the tree, exit | 14.7 s | 0.6% | 0.9 | 0 | 9.51 GB |

Checks, the document checks among them, are 1,854.8 s, 78.4% of the wall: `build/` 751.9 s, `tree/` 638.0 s, `world/` 442.8 s, `document/` 22.0 s. Ranked: `build/edit-batch` 565.2 s over 6 runs, `tree/render-plan` 322.8 s, `world/shut-ways-learned` 259.3 s, `build/blockout-battery` 131.0 s, `world/exported-paths` 98.4 s, `tree/finished` 88.9 s, `tree/packtest-quota` 34.2 s, `tree/plays` 34.2 s, `tree/attached-writes` 32.5 s, `tree/signal-coverage` 32.3 s, `world/gates-separate` 29.0 s, `tree/branch-paths` 24.0 s; no other run is over 19 s.

**Where a build that changes nothing spends 738.6 s** (874.6 CPU seconds, 1.18 cores):

| Phase | Wall | Share | Peak RSS |
|---|---|---|---|
| Load, parse, validate, analyse, plan (the document checks, 21.5 s) | 23.2 s | 3.1% | 0.34 GB |
| Assemble (13.2 s); the pristine world fingerprinted (11.9 s) | 25.1 s | 3.4% | 2.75 GB |
| Edit replay: six batches laid, each batch's two worlds fingerprinted | 166.9 s | 22.6% | 3.97 GB |
| Judged columns, cost | 6.0 s | 0.8% | 1.72 GB |
| The frames closure | 347.9 s | 47.1% | 1.72 GB |
| Holders, relight, stances, links, seats, population | 68.5 s | 9.3% | 2.81 GB |
| World block: derivations alone | 5.2 s | 0.7% | 1.74 GB |
| Guidance and emission (69.5 s of it one stretch on one core) | 72.6 s | 9.8% | 2.73 GB |
| The tree checks' traces verified | 22.8 s | 3.1% | 4.85 GB |
| Write the tree, exit | 0.4 s | 0.1% | 2.65 GB |

**The gallery primary**, same instrument, prefabs from `tools/ci/gallery-prefabs.py` with the same binary: cold 111.9 s (GNU `time` 112.0 s), 2.63 GB (GNU `time`'s maximum resident set, 2,633,280 kB; *as built:* the largest of the sampler's 111 samples is 2.58 GB, its one-second grain missing the last second), 269.2 CPU seconds; `build/edit-batch` is 79.0 s of it over 15 runs (70.6%), the review worlds and the tree checks after them 10.3 s, emission 4.1 s. No edit: 9.2 s, 0.48 GB, of which guidance and emission 3.4 s.

## 2. What the profile says

1. **Fingerprinting a world costs as much as assembling it.** A world fact is fingerprinted by serialising every cell: `SectionMap` serialises as a map of its cells, and the canonical encoder (`check::fingerprint`) encodes each entry on its own and sorts them. With no edit the stretch in which the pristine world's trace is verified is 11.9 s, against 13.2 s to assemble that world, and the edit replay takes 166.9 s where laying the same six batches takes 28.2 s in the cold build (593.4 s less 565.2 s of checks): each batch fingerprints `edit-world` and the `before` world inside `edit-laid`. About 160 s of the no-edit build is fingerprints of worlds that did not move.
2. **One derivation is 14% of a cold build and 47% of a build that changes nothing.** `mayhold::close_dated` runs the whole closure once over all writes, once over the undated ones, once for each dated cause, once for each dated step and once for each complement it meets, one after another on one core, and each run builds its own index of the placed world (`Placed::of`, `MayHold::new`). On the town it derives 19 breaks and 13 reader cells.
3. **A batch of the edit script is judged over the whole world, once a batch.** `edit::judge_batch` relights, seats, stances and walks the world after every batch. On the town the first batch costs 152.9 s and the five after it 54.2 to 94.4 s; of a batch of 88 s, about 22 s is fingerprinting its two worlds, 12 s deriving the judged world's geometry and light, and 50 s four reach closures and the graphs under them, each closure taken whole over a world that differs from the last batch's by that batch's writes. Three of the town's six batches and fourteen of the gallery's fifteen are applied at build, and no body ever stands in the world between two of them.
4. **The tree checks run one after another on one core.** The 25 checks over the emitted tree hold 638.0 s. Sixteen review worlds are encoded in turn at 19 s each (6 s on one core counting ground, 10 s encoding on 9 cores, 3 s building the sight grid), and 10 of the 16 are distinct by SHA-256. The call chains of the same tree are measured by `tree/packtest-quota` (34.2 s), inside `tree/finished` (35.2 s to its `chain binding` line) and by `tree/plays` (34.0 s), and at least once more by emission (`chain::declare_over`). The absent-member census inside `tree/finished` is one stretch of 53.6 s. *As built:* that stretch runs from the absent-member census's line to the end of `tree/finished`; the census itself is 0.1 s of it, and a sample by function puts it in the score-seeding census (`seeding::census`, 62%) and the batch-state judge (`batchstate::check_tree`, 34%).
5. **The shut ways cast their eye lines seven configurations wide.** `world/shut-ways-learned` examines 749,001,777 eye lines and casts 149,111,982 of them in one stretch of 254.7 s at 6.3 cores: `nav::learned::verify_with_eye` maps over its 7 configurations and walks each configuration's cells on one thread.
6. **Emission is one core.** Between the `shipped templates` line and the placements ledger a build spends 70.8 s cold and 69.5 s with no edit on one core: the sentinels, the resource pack, the expansions and `emit_player`. *As built:* a sample by function puts 92.6% of it in `chain::declare_over`, the last writer, and 85.1% in `chain::populations_of`, which parsed every line once per declared tag; the writers themselves are under 6%.
7. **Memory peaks late.** The peak of 11.43 GB falls in the last tree checks, 1,047 s after the last reach closure is taken; the resident set falls to 4.0 GB after the edit replay, stands at 7.4 GB when emission starts and climbs through emission, the review worlds and the checks after them. That reads as memory held after its last use, and is not established: this instrument reads the resident set, not the heap.

## 3. A world's fingerprint is its sections' **[cited — `keyed-proofs.md` rule 5; ADR-0037 §1; mechanism authored]**

- `SectionMap` keeps a fingerprint for each section: the SHA-256 of the section's cells in key order with their values, taken when the section is first asked for it after a write and kept until its next write. A section store's fingerprint is the SHA-256 of its sections' coordinates and fingerprints in key order. The canonical encoder reads a section store as that fingerprint, through one hook in `check::fingerprint`; no other serialiser does.
- Two stores that hold the same cells have the same fingerprint whatever sequence of writes made them: a section's fingerprint is over its cells, never over its palette's order or its paging.
- A fact that holds another world by value fingerprints it by the same rule; `edit-laid`'s `before` is a section store and costs what its written sections cost.
- The phase log gains one line a fingerprint that takes over 100 ms: `fact <id> fingerprinted in N ms`.
- **Expected**: the no-edit town's edit replay 166.9 s → at most 40 s; the pristine world's fingerprint 11.9 s → at most 1 s; the sum of fingerprint lines in a no-edit build of the town at most 15 s. Numbers to verify.
- **What holds it.** The section store's agreement test (`a_section_store_answers_what_a_map_answers`) gains the fingerprint: over its generated edit sequences, two stores equal cell for cell have equal fingerprints, and one differing cell moves the fingerprint of exactly one section. `tests/it/proof_store.rs` holds cold equal to kept as it does at the ground.

## 4. A small derivation is kept **[cited — `keyed-proofs.md` rules 5 and 7; reverses spec-0151 §10.7's last sentence for the derivations named here]**

- `check::Stored<T>`: a derivation `fn(&Reads) -> T` whose value encodes and decodes (`Serialize + DeserializeOwned`). Its reads are recorded as a check's are; its trace keeps them and the value's encoding. When its trace verifies, its value is decoded from the store and the derivation does not run. It is a derivation: emission may read its value.
- A build reads stored derivations in every mode, a look included; `--cold` reads none and overwrites them. The store is spec-0151's (`<campaign>/.out/proofs/`), the engine named first.
- The first stored derivation is the frames closure (§5). A derivation joins only with a measurement that shows its cost in a build that changes nothing, and with its value's size stated.
- **What holds it.** For every stored derivation, the value decoded equals the value derived (`tests/it/proof_store.rs`, over every fixture and the gallery primary), and the three builds of that test write equal trees. The unsound shapes of spec-0151 §15 apply unchanged, and its planted cell, skipped field and non-deterministic derivation are planted in a stored derivation and each is red.

## 5. The frames closure **[authored]**

- `close_dated` builds the placed index once and hands it to every pass.
- The passes after the first are independent of one another: they run through `par::map` and are folded in the order of their keys, so the closure is the closure the sequential loop derives.
- `closure_of` is a stored derivation. It reads the judged world and four projections of the plan — the runtime writes, the runtime clears, the blocks a member may place and the dated causes — each a fact of its own, and a line of dialogue moves none of them.
- **Expected**: town cold 332.8 s → at most 40 s; no edit and one line of dialogue 347.9 s → at most 2 s. The round prints how many passes the town's closure makes; the first number rests on that count being at least eight.

## 6. A batch's world is judged where a body can stand in it **[authored; the comment at `edit::check_batch_invariants` is the source: "Naming the batch is what this call site adds"]**

`build/edit-batch` judges two things at the ground: what a batch wrote, and the whole world after it. This spec holds them apart.

- **What a batch wrote** is judged for every batch, as at the ground: a falling block with no support (`DW0313`), each placement verb's delivery (`DW0864`, `DW1191`), a write onto a trap's hardware (`DW0352`), a write inside a region a runtime write lays (`DW0353`), a support carved away (`DW0354`, `DW1180`). These read the batch's writes and the cells round them.
- **The world after a batch** is judged where that world is one a body can stand in. A batch applied by an effect makes such a world and is judged in it, as at the ground. Batches applied at build are all laid before any player joins: the world after the last of them is the built world, which every check of the final world judges, and the worlds between them are judged by nothing.
- **The refusal names the batch, as at the ground.** When a check of the final world refuses under a code the batch judgement lists and the script has a batch applied at build, the bench walks the replay with the ground's judgement and prints the first batch's refusal, in the ground's words; where no batch's world is refused, the final check's refusal stands. This work is done only for a build that is refused.
- **Every code is still raised.** A committed table names, for each code `build/edit-batch` lists for the world after a batch, the check of the final world that lists it; a test holds the table to both lists. A code with no such check keeps its judgement after every batch.
- **This is a loosening**, declared in those words, for one shape: a script whose batch applied at build breaks a world invariant that a later batch applied at build restores is refused at the ground and builds after this spec. No player stands in the world it was refused for. It can let that script ship and nothing else. Where a campaign has two defects, which is named first can differ; that it is refused cannot.
- **Expected**: town `build/edit-batch` 565.2 s → at most 300 s with §3 (three batches judged, not six); gallery 79.0 s → at most 12 s (one batch judged, not fifteen).

## 7. Checks handed the same facts run side by side **[authored; possible because of spec-0151 §2: a check is a function item that captures nothing]**

- **A group.** `Checks::run_group(checks, reads)` runs checks that are handed the same facts. Each has its own recorder and its own sink. A member sees the kept values and the proving tree as they stood before the group, never what another member yields. The members' yields are folded in registry order, so the lines, the findings, the proving tree and the store are what running them in that order writes.
- **The rule is the same at every thread count.** `DELVEC_THREADS=1` runs a group's members one after another under the same rule, and writes the same bytes.
- **A member that needs another's yield is not of its group.** When the fold finds a member asked for a kept value or a proving file that another member of the group wrote, the build ends in the internal tier and names both. *As built:* the fold holds each member to the yields of the members before it in registry order — an earlier member's — which is what running them in that order would have handed it; a later member's yield is absent in both orders. `Reads::has_kept` is held to the same rule.
- **The groups** are the runs of checks `emit_all` and `prove_world` already hand one set of facts: the proofs over the assembled world, the world block's runs, the checks after emission. The edit replay's world judgements form one group: each is handed its batch's world as laid (the store's sections are shared, ADR-0037), and the replay goes on laying.
- **One thread budget.** A map inside a member takes threads from the process's count, not a count of its own: `par` hands out at most `DELVEC_THREADS` workers over every map in flight.
- **Expected**: the 25 checks over the emitted tree, 638.0 s in turn at the ground, take the wall of their longest member; with §8 and §9 that is at most 100 s on the town. One line of dialogue re-runs 233.9 s of tree checks at the ground and at most 100 s after.
- **What holds it.** `tests/it/thread_count.rs` builds at one thread and at eight and compares both trees and stderr. A check made to read a value its group-mate keeps is red at both counts.

## 8. A story state's world is encoded as its difference **[authored; ADR-0037 §2 for the strips]**

- A review world whose configuration, clock and placed rows equal an earlier one's is not encoded again: its files are the earlier world's bytes under its own key. *As built:* the key is the world's writes in firing order, its ledger rows and its day time, the inputs the encode reads; two configurations that lay the same writes share it.
- A review world that differs from the load world is encoded from it: the chunks within the light flood's reach of a differing cell are lit, encoded and compressed; every other chunk's payload is the load world's. The ground count and the sight grid are taken the same way, from the load world's and the difference.
- Each world's line and SHA-256 are what they are at the ground.
- **Expected**: town `tree/render-plan` 322.8 s → at most 60 s. The line `review worlds:` gains how many chunks were encoded and how many were taken from the load world, neither zero on the town.

## 9. The call chains are measured once **[cited — the constitution, *one question, one implementation*; spec-0151 criterion 13(b)'s debt]**

- The measure of a pack's call chains (`chain::measure`) is a demanded fact a pack: it reads that pack's function files and the declared populations. `tree/packtest-quota`, `tree/finished` and `tree/plays` ask for it, and emission's `load` line is written from the same derivation.
- `tree/plays` no longer reads the world and the emitted bytes together: it reads the plan with its dialogue unspoken, its premise hashes read the shipped `content/` files, its trial packs' quota reads the chain fact — whose fingerprint an edit that changes no chain leaves where it was — and it asks for no other byte of the player tree. A part of it that must read a line of dialogue becomes a check of its own that reads no world. This closes criterion 13(b) of spec-0151: an edit to a line of dialogue re-runs no check that read a world section.
- **Expected**: town cold less 68 s (three measures of 34 s become one); `chain measure:` prints how many times it was derived, one a pack.

## 10. The remaining stretches **[authored]**

Each is one measured stretch whose inside this instrument does not see. The round that takes one samples it by function first, and its commit names what it found.

- **The shut ways.** A configuration's cells are judged through `par::map` in chunks of the route's order and folded in that order. Expected: `world/shut-ways-learned` 259.3 s → at most 80 s.
- **Emission.** The writers of the player tree that read no other writer's output run through `par::map` and are folded in path order. Expected: 70.8 s → at most 25 s, in every build, a look included. *As built:* the stretch was `chain::populations_of` (§2.6); a population's lines are parsed only where they name its tag, and the measure derives the populations once.
- **The absent-member census** inside `tree/finished`: 53.6 s on one core. Expected: at most 15 s. *As built:* the stretch is the score-seeding census and the batch-state judge (§2.4); the seeding census indexes its co-writes once by objective, and the batch-state judge judges the templates through `par::map`, folded in path order.
- **The document checks** are put on the store with the rest of the bench. Expected: 21.5 s → at most 2 s in a build that changes no document.

## 11. A build states what it spent **[cited — the constitution, *host hardware never caps a capability*]**

- `delvec build` prints, last: `cost: wall W s — derivations D, emission E, checks C (R ran, K kept), fingerprints F; peak resident P` and writes `<campaign>/.out/build-cost.json` with the same figures and one row a phase mark. The peak is the operating system's own figure for the process. Nothing of it enters the build tree.
- `tools/maintenance/phase-table.py` folds a stamped stderr and a file of resident-set samples into §1's tables. It is the instrument every measurement of this spec is taken with, and its output on the ground's logs is §1.
- **Peak memory is held, and its holders are measured before any is cut.** §13 holds every build to the ground's peak. The closing round takes a heap profile of the cold town at the peak (`heaptrack`, ADR-0037's second instrument) and records the holders; a mechanism that cuts one is a later spec's, written from that profile.

## 12. What one changed block costs, and what this spec leaves

A block changed in a piece moves the pristine world, so every check that reads a world runs: after this spec a one-block edit costs a cold build less the checks that read no world, which is the cold build's target. Spec-0151's criterion 13(d) asked that the reach closures whose sections exclude the block be kept, and its closing measurement found no world read by section keeps a check that iterates the world. That finding stands. What would make a block edit cost a fraction of a cold build is a closure recomputed from the cells that moved and a relight of the same, with each check reading the closure and never the world; the measured prize is the reach and light work of a cold build after this spec, which the closing round states from its own profile. It is recorded as the open debt of 13(d), with that number, and is not built here.

## 13. The targets

Measured as §1 measures them: the same host class with nothing else running, release `delvec` force-rebuilt, GNU `time -v`, each edit from the store a cold build left, the edits spec-0151 criterion 13 names.

| Build | Town at the ground | Town after | Gallery at the ground | Gallery after |
|---|---|---|---|---|
| Cold | 2,364.5 s, 11.43 GB | at most 1,080 s, at most 11.5 GB | 111.9 s, 2.63 GB | at most 50 s, at most 2.7 GB |
| Look | 578.3 s, 4.04 GB | at most 270 s, at most 4.1 GB | 10.1 s | at most 10 s |
| No edit | 738.6 s, 4.85 GB | at most 180 s, at most 4.9 GB | 9.2 s, 0.48 GB | at most 9 s |
| One line of dialogue | 958.5 s, 5.62 GB | at most 330 s, at most 5.7 GB | 17.2 s | at most 15 s |
| One enclosed block | 2,345.0 s, 9.32 GB | at most 1,080 s, at most 9.4 GB | 108.4 s | at most 50 s |

The ground's figures for the town's look and enclosed block, and for the gallery's look, line of dialogue and block, are spec-0151's closing measurements. The estimate behind the cold town's bar, by §1's rows after §3 to §10: 24 + 15 + 160 to 290 + 6 + 40 + 51 + 133 + 65 + 90 + 139 + 75 + 100 + 15 = 913 to 1,043 s. The bar is the criterion; the estimate is a number to verify.

## 14. Where this is unsound, stated plainly

1. **A section fingerprint that omits what a cell holds** keeps a pass across a change to it. Direction: it can let something ship. The agreement test of §3 and the probes built from the primary's store (spec-0151 criterion 14) are what meet it.
2. **A stored derivation whose value does not round-trip** hands emission a different value than deriving it would. Direction: it can move an emitted byte. §4's test compares the decoded value with the derived one and the trees of three builds.
3. **A group member that reads a process-wide cell another member writes** is a race, and its result can differ from one run to the next. Direction: either. The thread-count test compares one thread with eight; spec-0151 §15.1's cells are enumerated again by the round that builds §7, and each is shown to be written before the first group or never. *As built:* one is written after the first group — the reach bank's cap (`nav::set_bank_cap`), set after the edit replay's group, so the replay's members run under no cap; the cap decides what a bank keeps, never an answer, and the trees are byte-identical.
4. **The table of §6 is a reading.** A code the batch judgement raises over a world that no check of the final world raises would stop being raised for a batch applied at build. The test holds the table to the two `codes` lists, which `hold_to_listed` holds to what each check raises.
5. **A review world encoded as a difference** is wrong where a chunk outside the light flood's reach of every differing cell differs. Each world's SHA-256 is compared with the ground's on the gallery, the town and every fixture that writes one.

## 15. The implementation cut

One feature branch, `feature/build-speed`. Each round keeps its own branch and enters by a local merge. At most three run at once. Every round's first act is a sample by function of the stretch it takes, and its last is §1's table for what it changed, in its commit body.

1. **The frames closure, side by side** (§5 without the store). Files: `compiler/mayhold.rs`. With 2 and 3.
2. **The review worlds** (§8). Files: `compiler/view/review.rs`, `compiler/view/world.rs`. With 1 and 3.
3. **The shut ways and the absent-member census** (§10). Files: `compiler/nav/learned.rs`, `compiler/absent.rs`. With 1 and 2.
4. **The store** (§3, §4, the frames closure stored, the document checks on the store, §11's line and tool). Files: `compiler/sections.rs`, `compiler/check.rs`, `compiler/check/`, `cli/campaign.rs`, `tools/maintenance/phase-table.py`, `docs/reference/tools.md`. After 1; with 5 and 6.
5. **The batches** (§6). Files: `compiler/edit.rs`, the replay loop of `compiler/emit/mod.rs`, `e_edit_batch` in `compiler/emit/checks.rs`, the table and its test. With 4 and 6.
6. **Emission** (§10). Files: `compiler/emit/player.rs`, `compiler/emit/functions.rs`. With 4 and 5.
7. **The chain fact and `tree/plays`** (§9). Files: `compiler/chain.rs`, `compiler/emit/checks.rs`, `compiler/emit/facts.rs`, `compiler/play/`. After 4 and 5; with 8.
8. **Groups** (§7). Files: `compiler/check.rs`, `par.rs`, `compiler/notes.rs`, `compiler/emit/mod.rs`, `compiler/emit/routes.rs`, `tests/it/thread_count.rs`, `docs/reference/keyed-proofs.md`. After 4 and 5; with 7. Rounds 7 and 8 both edit how `emit_all` hands facts to the checks after emission: 7 merges first, and 8 merges the feature branch in before it enters.
9. **Closing** (alone, last). On the assembled branch: the whole suite with `--no-fail-fast`; the gallery ladder with the baseline regenerated once and every row attributed; §13's ten builds; the heap profile of §11; `docs/reference/compiler.md`; every criterion read against the head, a criterion not met recorded as a debt with its measurement.

Rounds 1 to 3 and 6 move no fact and no trace: each is proven by the whole tree of the gallery primary and of the town being byte-identical to the ground's.

## Acceptance criteria

Checked against the ground: none holds there. Each states what it binds to.

1. **No byte moves.** The whole tree — player and proving — of the gallery primary, of the town and of every fixture campaign that builds is byte-identical to the tree the ground's `delvec` writes from the same inputs. Binds to those campaigns, the count of files compared printed, not zero.
2. **Determinism.** Each of those campaigns built twice cold, and once from the store, writes three equal trees; built at `DELVEC_THREADS=1` and at eight, equal trees and equal stderr up to the `proofs:` line. Binds to the same campaigns.
3. **Every verdict stands.** The suite is green with `--no-fail-fast`; the gallery coverage gate refuses every probe with the code it names; the town's `validation/craft-report.json` is byte-identical to the ground's. The one verdict that moves is §6's, bound by a fixture that is refused at the ground and builds at the head, and by every existing test that reads `after world-edits batch` passing unchanged. Binds to every test, every probe a build refuses, and that fixture.
4. **A world's fingerprint is its sections'.** §3's agreement test is green; with the section fingerprint made to skip a cell's value it is red. The no-edit town's fingerprint lines sum to at most 15 s. Binds to the generated sequences, their count printed, and to the town.
5. **A stored derivation round-trips.** §4's test over every fixture and the gallery primary; the three planted shapes each red. Binds to every stored derivation, the count printed, not zero.
6. **A batch's world is judged where a body stands.** On the gallery the bench runs `build/edit-batch`'s world judgement once and on the town three times, each count printed on the `proofs:` line beside the batches laid; the table of §6 names a final check for every world code or the code is judged after every batch; a script whose second batch opens a void under the route is refused naming that batch, in the ground's words. Binds to the batches of both campaigns and to every code of the table.
7. **A group writes what its order writes.** Criterion 2's thread comparison; the planted group-mate read is red at one thread and at eight; `par` never runs more workers than `DELVEC_THREADS` (a test counts them under nested maps). Binds to every group, the count of groups and of members printed.
8. **A review world is encoded once, and as its difference.** Every review world's SHA-256 equals the ground's on the gallery, the town and every fixture that writes one; the town's line states chunks encoded and chunks taken, neither zero; with the difference made to miss one differing cell's chunk, a world's SHA-256 moves and the test is red. Binds to every review world written, the count printed.
9. **The chains are measured once.** `chain measure:` prints one derivation a pack on the gallery and on the town; with one line of dialogue changed, from a cold build's store, no check that read a world section runs, on the gallery and on the town. Binds to the packs, and to the checks that read a world section, their count printed, not zero.
10. **A build states what it spent.** `cost:` is the last line of every build and `.out/build-cost.json` holds the same figures; its wall agrees with GNU `time`'s within one second and its peak with GNU `time`'s maximum resident set within 1%, on the ten builds of criterion 11. `phase-table.py` over the ground's logs reproduces §1's tables. Binds to those ten builds.
11. **The targets.** Each of §13's ten cells is met, measured as §13 says, with the instrument's revision, the host's load at start and both readings of wall and of peak in the commit body. Binds to ten builds.
12. **The pages.** `docs/reference/compiler.md` states the section fingerprint, stored derivations, the batch rule, groups, the `cost:` line and every line a build gains; `docs/reference/keyed-proofs.md` no longer lists the side-by-side scheduler as not taken; `docs/reference/tools.md` lists `phase-table.py`; `check-dw-codes.py`, `check-reference-versions.py`, `check-numbered-doc-index.py` and `check-required-contexts.py` are green.

## Measurements this spec states, and who owes them

Each is written into the commit body of the round named, with its instrument by exact revision, on one host with nothing else running, release binaries.

| Measurement | Owed by |
|---|---|
| The count of passes the town's frames closure makes, and the stretch before and after | round 1 |
| The review worlds: distinct of written, chunks encoded and taken, `tree/render-plan` before and after | round 2 |
| The shut ways' and the census's stretch by function, before and after | round 3 |
| Every fingerprint over 100 ms on the no-edit town, before and after; each stored derivation's value size; the store's size | round 4 |
| The table of §6; `build/edit-batch` on the gallery and the town before and after; the fixture of the loosening | round 5 |
| Emission's stretch by function, before and after, in a look and in a proven build | round 6 |
| The chain measure's count and time; the dialogue edit on both campaigns | round 7 |
| The groups, their members and each group's wall against the sum of its members; peak resident set with groups on and off | round 8 |
| §13's ten builds; the heap profile at the cold town's peak; the reach and light seconds of a cold town build, which is §12's number | round 9 |
