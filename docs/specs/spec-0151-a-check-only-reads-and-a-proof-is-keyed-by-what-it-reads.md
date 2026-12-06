# spec-0151: A check only reads, and a proof is keyed by what it reads — derivation, emission and check are three kinds of work held apart by types; a look build runs no check; every diagnostic declares its kind and its kind alone decides whether it refuses; and a check runs again only when a fact it read has moved

- **Status**: Proposed
- **Depends on**: ADR-0040 (Proposed, revised with this spec) and ADR-0041 (Draft), whose eighth step this is, with its §4.8 (what refuses) and §4.9 (a round, and a release). spec-0150 (ADR-0041 step 7) is on `main` (`compiler::click` carries the click question §6 places; `DW1179` is its code).
- **Ground**: written against `main` at `c1791207cf96c0c3e9eb8fd35f5042dad2250ede`. Every statement about the tree is true at that revision unless it names another. Two other refs are read: `origin/refactor/pure-checks` at `a640b7dfc` (the first build of ADR-0040, §14) and `origin/feature/bot-performs-plays` at `e0c632cb1` (step 7).
- **What it is for**: a creator who changes one line of dialogue waits for every proof of the whole map again, and a creator who only wants to look at a room waits for them too. A check that judges a taste the creator never declared stops the build. After this spec a look is built without a single judgement and says it is unproven; a proven build runs again only the checks whose facts moved; a check refuses only where it judges validity, the engine's own output, a danger, a declared claim or the player's protection, and otherwise writes a report and lets the build go on.
- **Research**: `docs/reference/keyed-proofs.md`. Every rule below is marked **[cited]** (the constitution, an ADR, a spec, or that page) or **[authored]** (a decision of this spec).
- **Numbers**: spec `0151`. The implementation needs the numbers §16 lists; this spec consumes none of them.
- **Non-goals**: keeping the result of a derivation between builds (§10.7); a verdict of PackTest or of the bot kept at anything finer than the whole tree (§11); checks run side by side; any change to what a claim proves, except the one §13 names; any model of vanilla behaviour.

## 1. Three kinds of work **[cited — ADR-0040 §1, §2]**

A build does three kinds of work. A **derivation** computes a fact. **Emission** writes the player tree from the campaign and the derivations. A **check** judges what was declared against the derivations and the emitted bytes, and writes the proving tree. Nothing a check yields is read by a derivation or by emission.

The two trees, by one table in the compiler (`compiler::check::tree_of(path)`, the only place a path is classed):

| Tree | Paths | Written by |
|---|---|---|
| player | `datapack/`, `server/`, `creator-datapack/`, `resourcepack.zip`, `SKINS.md` | emission |
| proving | `validation/`, `packtest-datapack/`, `trials/`, `critical-path.json`, `render-plan.json` | checks |

`manifest.json` indexes both and is written last. A path neither row holds is refused by the table's own test.

**What stands in the way today.** In `crates/delvec/src/compiler/emit/mod.rs` (2,811 lines), `emit_all` is one function from the entry-anchor refusal to the manifest. Read at the ground, these are sites where a value an emitter reads comes out of a call that also refuses, or out of a judgement's result. The list is a reading, not a trace; the trace is criterion 2.

| Value emission reads | Produced by | Refuses in the same call |
|---|---|---|
| the plan with the campaign's own writes; with a solid body's frames | `authored::space::Account::read`, `sculk::solid_body_frames` | yes |
| the edited world, the edit commands and batch bounds | `edit::replay_taking` | yes, per batch |
| the walked world, the holder stances, the relight fixtures | `holders::final_walk` | `DW0210`/`DW0211` and the stance verdict, read off its result |
| each trap's dispense act | `dispense::resolve` | `DW1167`/`DW1166` |
| the relinked path | `nav::with_links_taken` | yes |
| respawn seats, party seats | `nav::fix_seats`, `nav::fix_party_seats` | `DW0316`, `DW1141` |
| the branch crossings | `branch_transport_overlay` | `DW0494` |
| the strike locks, the witness counts that index the exported path | `prove_assemblies`' binding | yes |
| each assembly's `view_range` | `framing::view_ranges` over the proof's place reach | — |
| NPC and actor walks, wave seats and rings, lane routes, payload plans, the stake table, the pulse rows, census cells, the plays | `prove_world`, as fields of `WorldProofs` (28 fields; `emit/routes.rs`, 1,810 lines) | yes, throughout |
| the trap gates' hardware | `trap_gate_hardware` | yes |
| the language files | `lang_assets` | yes |
| the first line of the delve's `load` | `chain::declare`, which measures every datapack of the tree, the PackTest pack included (`chain::measure`) | — |
| the respawn seats and the party seats as the emitters read them, and six more cells of the plan whose readers the trace sorts (`presses`, `answer_plans`, `acts`, `act_stances`, `entry_assembled`, `area_clicks`) | eight `OnceLock` fields of `Plan`, filled through `&Plan` by whichever pass reaches them | — |

`emit_functions` takes nineteen arguments beside the plan; fifteen of them come out of rows of this table.

## 2. The separation, in types **[authored, under ADR-0040 §3]**

`compiler::check` is a new module and owns these types. No other module defines a way for a check to read or to write.

- **`Derived<T>`**: a derivation's result — the value, and its shortfalls (§3). Emission takes the value. Only a check can take the shortfalls out.
- **`Fact<T>`**: a value a check may read, with an id and a fingerprint (§10.2). A derivation's value is a fact; so is each file of the player tree, each input document and each prefab's bytes.
- **`Check`**: `{ id, codes: &[DwCode], run: fn(&Reads, &mut Sink) -> Verdict }`. `run` is a function item. It captures nothing, so whatever it judges it asks of `Reads`.
- **`Reads`**: hands a check a fact and records the fact's id and fingerprint, in the order asked. It hands nothing else: no `&Plan` reaches a check except as a fact.
- **`Sink`**: where a check writes — a finding (a code and its words), a binding line, a file of the proving tree, and a value kept for a later check, which that check reads as a fact. `Sink::put` refuses a path of the player tree.
- **`Checks`**: the bench. Checks are registered in one fixed order, which is the order their findings print in. The bench runs a check, or takes its yield from the store (§10), or — in a look build — does neither.
- **Emission** is handed `&mut PlayerTree` and the derivations. `PlayerTree::put` refuses a path of the proving tree.

Three rules the types need help with, and what holds each:

- **A function that derives and judges in one pass is split.** `edit::replay_taking` lays batches (a derivation) and proves each (a check over the laid world); `light`'s relight places fixtures (a derivation) and measures darkness (a check); `holders::final_walk` returns stances and a verdict, and the verdict becomes a check. No argument tells a derivation whether to judge, and no judgement is computed and then left unread.
- **The plan holds no cell filled after it is built.** Each of the eight `OnceLock`s becomes a derivation's result, read by emission as a value and by checks as a fact.
- **The quota.** `chain::declare` measures the player tree and writes the delve's `load`. The PackTest pack's own `load` states the quota its functions need, measured over both packs, and runs after the delve's. `DW0984` judges each function against the quota of the pack that ships it.

**The proof of the whole** is one test, `tests/it/look.rs`: every fixture campaign and the gallery are built proven and built `--look`, and the look tree equals the proven build's player tree file for file, with no exception.

## 3. When a derivation cannot derive **[authored]**

A derivation falls short in two ways and judges in neither.

- **A shortfall**: part of what was declared cannot be derived — a wave with fewer cells than mobs, a walk with no route, a checkpoint with no safe cell beside it. The derivation returns what it derived and records the rest. One check per derivation reads the shortfalls and refuses the first with the code and the words that refusal has at the ground. Emission writes from what was derived.
- **Underivable**: the input gives nothing to derive from — an anchor that resolves nowhere, a layout with no solution, a document that does not parse. The derivation returns `Err(Underivable)` carrying a code whose kind is validity (§7), and the build stops there in every mode. `Underivable::new` accepts a validity code only; a test enumerates every constructor call.

`Plan::build`'s refusals are classed by this rule one by one: each is underivable, or it becomes a shortfall. A look build never ends in an internal error on a document `delvec validate` refuses: it builds, or it stops with a derivation's diagnostic.

## 4. A look build **[cited — ADR-0040 §4; the constitution's tiered testing]**

`delvec build <dir> --look -o <out>` runs load, parse, the derivations and emission. The bench runs nothing and reads no store. No proving file is written.

- `manifest.json` carries `look_only: true` and indexes the player tree alone.
- It prints `look: unproven — C check(s) not run; S shortfall(s) left unrefused`, and names up to three shortfalls. Counting what the derivations recorded is not judging it.
- `--look` is refused beside `--perturb` and beside `--cold`.

Who builds one, and who refuses one (§12): `tools/creator/playtest-server.sh … --stage-anyway` builds with `--look`; `tools/creator/staging-gate.py` refuses a look tree before it reads a row; `validation/Dockerfile.delve` refuses a tree whose manifest carries `look_only`.

## 5. What a check is, on the bench **[authored]**

Everything that judges runs on the bench: the document checks of `delvec validate`, the analysis of `delvec analyze`, and every proof `emit_all` and `prove_world` take. `delvec validate` and `delvec analyze` run the first checks of the same registry and stop; `delvec detail --check` and `verdict_with_warnings` run the bench and discard the trees. A code is raised by a check that lists it in `codes`, or by `Underivable`; a test holds every declared code to at least one of the two.

A check that only writes a ledger — the resource cost, the placements, the content ledger — is a check whose verdict is always a pass. `cost::ResourceCost::of` stays a derivation, because the reach bank's cap is set from it; its line prints in every build and its file, `validation/resource-cost.json`, is written by a check.

## 6. Where a body can be, and what a click meets **[cited — ADR-0040 §5; spec-0147 §5.3]**

**The body question** has one entry point, `nav::World`: the rest relation (`rest_kind`, `rests_with_body_in`, `swum_at`), the edges out of a state (`body_edge_cells`) and the closure (`body_reach`, `body_flood`, `body_route`, `body_region_rooted`). All exist at the ground. So does a narrower predicate beside them: `World::is_standable` is `pub` and has 47 call sites in 21 files outside `nav/world/` (test modules excluded), each of which decides for itself what standing means; it does not count a fence top a body perches on, a climbable a body holds, or water a body floats in, all of which `rest_kind` counts.

- `is_standable`, `standable`, `standable_fp`, `is_occupied` and the other predicates the rest relation is made of become private to `nav::world`. A caller outside asks the relation: `rest_kind(c) == Some(RestKind::Standing)` where it means a body standing, `rest_kind(c).is_some()` where it means a body being there, the closure where it means reaching. The round states for each of the 47 sites which it meant, and for each site whose answer changes, the direction: whether the change can only turn a proof red, or can let something ship.
- The agreement test `nav/world/reach/agreement.rs` (1,784 lines at the ground, over parkour courses) gains the six shapes of the rest relation — dry floor, a step, a water surface, a swim, a body afloat, a flush ledge — asked of the graph and of every reader of where a body rests, against the blocks each course was built from. It is red on any difference, and red when a shape's courses never produce the state the shape is named for. The first build's version of this test (`f05923e70`, 420 lines) is its starting text.
- The per-piece models (`grammar::nav`, `schem::nav`) stay what the agreement test already holds them to: the same relation over a piece's own blocks, through `World::of_piece`.

**The click question** — what a click from an eye meets first — is `compiler::click` (`meets`, `stance`, `reaches`), with its ray, reach and sight sampler private and its own agreement test (`tests/it/click_agreement.rs`). Step 7 widens it (`click.rs` +697 lines at `e0c632cb1`) and adds `plan/path/perform.rs`, which exports the stance and the point a performed input is made at. It is a second question, not a second copy, and this spec fixes how the two relate:

- `click` depends on the body question and never the reverse. A stance a click is made from is a rest state: `click::stance` takes its candidates from the closure it is handed and asks `rest_kind` of each, where today it asks `is_standable`.
- `perform.rs` asks `click` for a stance and a point and asks `nav::World` for nothing about standing.
- Each keeps its own agreement test. The two share one generator of worlds, so a course of the six shapes is also a world a click is asked in.

## 7. Kinds **[cited — ADR-0041 §4.8; the constitution, *a check confirms intent; it never restricts*]**

Every diagnostic code declares one **kind**, and the kind alone decides its outcome.

| Kind | It judges | Outcome |
|---|---|---|
| `validity` | an input: malformed, unresolved, unknown to the pinned game, not buildable as written, or not licensed to ship | refuses |
| `danger` | content that acts on the server instead of the world, or reaches outside its own namespace | refuses |
| `engine` | the engine's own output, or a tool's check of itself | refuses |
| `protection` | harm a player cannot see or cannot avoid | refuses |
| `claim` | a claim of ADR-0041 §1, or any intent a document declares | refuses |
| `report` | a property no document declared | reports |

- **Declared where the code is.** `dw_code!` takes the kind as a third argument of `DwCode::new`, and its bare form (`const NAME: &str`, the 37 codes at the ground of a verb with its own exit table — `prefab`, `schem`, `render`, the view arms) takes it too, so a code cannot be added without one. A `claim` names its claim, one of ADR-0041 §1's ten or `declared` for an intent a field of a document states; a `report` names the intent (§8) whose declaration makes it refuse, or `none`. `Subject` and `about_the_engine()` go: `engine` is that fact for a code that refuses (`DW1042`); a notice about the engine's own tables that refuses nothing at the ground (`DW0813`, `DW1043`) is a `report` naming `none`.
- **One kind a code.** A code with two arms of different kinds is two codes. `DW0354`, which `docs/reference/compiler.md` lists both among the edit replay's refusals and among its advisories, is a known instance; the reading below finds the rest.
- **The outcome is computed.** `Diagnostic::warning` and every per-site severity go. A finding's severity is its code's kind, with one input: a `report` whose intent the campaign declares (§8) refuses, as a claim. Exit tiers are unchanged.
- **`delvec codes`** prints each code's kind, and on stderr the census by kind. The census is a computation over the registry, never a table.

**The reading.** At the ground the registry holds 571 codes (the catalog's one reader, `tools/lib/dwcatalog.catalog_rows()`: 571 rows, 571 distinct, over 166 pages, 0 detached; cross-check, 571 distinct quoted `DW` literals under `crates/*/src`), 33 more than ADR-0041's M2 read at `d878f9528`. Each is read once against these tests, in order, and takes the first that holds:

1. it judges an input as the `validity` row says;
2. it judges the engine's or a tool's own output;
3. it judges a danger;
4. it judges harm a player cannot see or avoid;
5. it judges a claim of ADR-0041 §1, or something a field of a document states — a `lighting` declaration, `"watch": "none"`, `learned: hidden`, a declared count;
6. otherwise it reports.

Three results are fixed here. The twelve codes of M2's protection row are `protection` and refuse: `DW0322` `DW0342` `DW0355` `DW0388` `DW0473` `DW0478` `DW0891` `DW0899` `DW0938` `DW0943` `DW0958` `DW0998`; a code added since that judges harm joins them and none leaves. The three families ADR-0041 §4.8 moves back are `claim`: a shut way got round (`DW1011`, `DW1063`; `DW1047` is `validity`), declared and inert, and the click-target half of bodies. A family is its definition, and its members are the reading's: of M2's sixteen declared-and-inert codes, `DW0950`, `DW0954` and `DW0995` judge a staged thing the forced route never meets live, which each row at the ground calls a design and refuses nothing for, so they are `report`; `DW0527`, a bundle that reads a datum after it wrote it behind a gate on that datum, is `report` naming no intent, because a bundle of exclusive transitions (one press that resets on a wrong state and advances on a right one) writes and reads its datum with no hazard and the rule cannot tell it from a hazard, so refusing it would restrict; the other twelve are `claim`. The reading is each code's own declaration (`Kind` in `crates/dsl/src/diagnostic.rs`, the third argument of `dw_code!`), and the vocabulary of intents is `Intent` in the same file, which §8 reads. Everything M2 read as validity, danger, licence, engine or story completability refuses.

**Moving a code from refusing to reporting is a loosening**, declared in those words, for exactly the codes whose kind is `report` and that refuse at the ground. It is made by the constitution's own rule — a diagnostic refuses when it judges an input's validity, the engine's own output, a danger, a declared claim or the player's protection, and every other diagnostic reports — and by no other consideration. It is sound only after §2: once no emitted byte is written from a check's result, a check that reports cannot change the tree. The commit that declares the kinds lists every loosened code.

## 8. A declared intent **[cited — ADR-0041 §4.8; placement authored]**

A campaign turns a report into a refusal by declaring the intent it reports under.

- **Where.** `world.json` gains `intents`, a list of members of a closed vocabulary, absent by default. ADR-0041 §4.8 says "its design document"; `design.json` is the optional record of approved reference pictures and holds no declaration, so the list stands in the one document every campaign has, beside `test_level`. ADR-0041's sentence is corrected with this spec.
- **The vocabulary** is the engine's and is fixed by the reading: each `report` code names at most one intent; each intent states one property a creator can want held, in a phrase ("play happens in the light", "every task can be found"); an intent with no code does not exist. It starts from the families of M2's report side that remain after §7 — light, sight and pictures; text, telling and guidance; encounter patterns and tuning; story coherence, cast and branches; world-building craft; bodies that are not click targets — and no intent spans two of them.
- **Effect.** Declared, every code of the intent refuses. Not declared, each finding is a row of the report. A declared intent that judges zero objects passes and says so with its count.
- **What a new campaign is handed.** The skill writes the intents a player would be stuck or lost without — light where play happens, a task that can be found — into a new campaign's `world.json` (ADR-0041's default). Looks, tuning and prose are not handed.
- **The gallery** declares every intent, binds each member, and carries one refusal probe an intent: the primary with one element that breaks it, refused with a code of that intent (spec-0039).

## 9. How a build reports **[authored]**

- `validation/craft-report.json`, written by every proven build: `intents` (each member of the vocabulary with `declared`, its codes, and how many objects its checks judged) and `reports` (each finding: `code`, `intent`, `at`, `message`), in bench order. It is written with zero rows when there are none.
- stderr, after the last check: `checks: N registered on the bench — refused 0; M report(s) under C code(s), by intent: <intent> n, …; → validation/craft-report.json`. A refusal prints as it does at the ground and names its kind.
- `--json` adds `kind` and `outcome` (`refuses` or `reports`) to each diagnostic object.
- The exit status is set by refusals alone.

## 10. A proof is keyed by what it reads **[cited — `docs/reference/keyed-proofs.md`; ADR-0041 §4.9]**

1. **A check is a task.** It is a deterministic function of the facts it asks `Reads` for (ADR-0006; rule 1 of the reference). Its **yield** is everything it gave `Sink`: verdict, findings, binding lines, proving files, kept values.
2. **A fact has a fingerprint**: the SHA-256 of a canonical encoding of its value — sorted maps, no address, no time, no hash order (rule 5). It is produced by one derive macro over every field of the fact's type; no fact's fingerprint is written by hand. It is computed when a check first asks for the fact.
3. **Reads are recorded, not declared** (rule 2). `Reads` notes each fact handed, in order. This admits a read that depends on an earlier one, which a check of a story world makes at every step.
4. **The trace.** When a check passes, the store keeps `{check id, engine, reads: [(fact id, fingerprint)], yield}` under the SHA-256 of the first three in canonical form, which is the check's **key**. `engine` is the SHA-256 of the running executable (rule 8; the reach bank's rule).
5. **Verifying.** Before running a check the bench looks up its last trace and compares each recorded fingerprint with the fact's fingerprint now, in the recorded order (rule 4). All equal: the check is **kept** — its yield is replayed into the `Sink`, line for line and file for file. Any differs, or no trace: the check **runs**. A kept check and a run check are indistinguishable in both trees and in every line but one (§10.9).
6. **Only a pass is kept.** A check that refuses is never stored, so a refusal is always raised by a check that ran in this build.
7. **A derivation that only checks read runs on demand and has its own trace** (rule 7). A reach closure, a story world's graph, a click's answer are **demanded facts**: `fn(&Reads) -> T`, with reads recorded as a check's are. A demanded fact stands when its own trace verifies, and then its fingerprint is taken from the store without computing it; it is computed only when a check that runs asks for its value. A derivation emission reads runs in every build and is not stored: a round's floor is a look build.
8. **Granularity starts coarse and is narrowed by projections** (rules 3 and 6). The first facts are: each input document; each prefab's bytes; the plan; the assembled world by section; each player file. Narrower facts are projections of these — the anchors, the path, the campaign with every string of the l10n inventory erased, the strings — and a check asks for the narrowest fact that holds what it judges. A check that asks for the whole plan is sound and is counted: `proofs:` states how many did.
9. **The store** is `<campaign>/.out/proofs/`, never committed, one file a check, named for the engine first; a run that writes removes every file another engine wrote (the reach bank's rule). A file that does not decode is read as absent. `delvec build` also keeps the reach bank at `<campaign>/.out/reach-bank/`, as `delvec detail` does at the ground and `delvec build` does not. The build prints `proofs: N run(s) of C check(s) — R ran, K kept; W read the whole plan; S read a world section, X of them ran; store B bytes` (a run is one row of the ledger: a check that judges each object of its kind runs once an object, so `N` counts runs and `C` the distinct checks; the `checks:` line of §9 counts the checks the bench registers), and writes `<campaign>/.out/proof-ledger.json`: the manifest's SHA-256, the counts, and a row a check with its key, `ran` or `kept`, and for a check that ran the first fact that had moved. Nothing of this enters the build tree, whose bytes depend on the build's inputs alone.
10. **`--cold`** reads no trace and no bank and overwrites both.

**What holds it.**

- **Cold equals kept.** `tests/it/proof_store.rs`: for every fixture campaign, a cold build, a second build with nothing changed and a third after the store is deleted write three equal trees and equal stderr but for the `proofs:` line; the second runs zero checks.
- **A wrongly kept pass shows as a missing refusal.** The gallery's coverage gate builds its primary cold and each of its probes from the primary's store (419 probe directories under `gallery/probes/` at the ground; about 180 of them reach a build, by the workflow's own comment, a number to verify). A probe is the primary plus one declared edit that must be refused with a named code; a check kept across that edit when it should have run leaves the probe unrefused, and the gate is red. The gate prints how many checks its probes kept, and a zero is a finding.
- **A narrowing is proven before it lands.** A commit that makes a check read a narrower fact names an edit outside the narrower fact that the check does not run for, and an edit inside it that the check runs for and refuses.

## 11. A round, and a release **[cited — ADR-0041 §4.9; the constitution's tiered testing]**

- **A round** is `delvec build`, then `delvec trial`. The build runs the derivations, emission and the checks whose facts moved; `delvec trial` runs the trials whose key moved (spec-0149). Nothing else runs in a round.
- **Before a release** the whole ladder runs once, from nothing: `delvec build --cold`, `delvec trial --all`, PackTest, the bot on the critical path and on each story world. `tools/creator/staging-gate.py --cold` refuses a build whose proof ledger shows a kept check or is absent, and a premise whose green row was measured on another manifest. The skill's release step passes `--cold`; staging for a playtest does not.
- **PackTest and the bot stay keyed by the whole tree.** A server tick can read any function and any cell, so the only sound read set of a run on a server is the tree it ran on, which is what its report binds to at the ground (`build.manifest_sha256`). This spec does not narrow it.

## 12. What changes in the tools **[authored]**

- `delvec build`: `--look`, `--cold`; the `checks:`, `proofs:` and `look:` lines; `validation/craft-report.json`; `manifest.json` `look_only`.
- `delvec codes`: the kind of each code and the census.
- `tools/creator/staging-gate.py`: refuses a look tree first, in one line, `--stage-anyway` overriding it with its `OVERRODE` line like every other refusal; reads `validation/craft-report.json` and carries the count of reports by intent into the admission token, refusing nothing for them; `--cold` (§11); the token's `proven.checks` records ran and kept.
- `tools/creator/playtest-server.sh` and `tools/lib/playtest-image.sh`: `--stage-anyway` builds with `--look`, and `look` is a component of the kept-image key.
- `validation/Dockerfile.delve`: refuses a tree whose manifest carries `look_only`, unless the playtest path built it for `--stage-anyway`.
- The skill pages (`references/build.md`, `ladder.md`, `hand-over.md`, `when-red.md`): a report is read and never stops a step; the default intents; `--cold` at the release step. `docs/reference/compiler.md`, `tools.md`, `playtest-methodology.md` and the catalog pages state what is built.

## 13. The two latent items **[cited — ADR-0040 §6]**

- **A choice is dated.** `flow::JournalStep` gains the options a story world's path takes in front of a step that complete no objective, and the chronicle dates each `happening`. Direction: it can only add a dated line, so it can only turn a contradiction proof red.
- **A path performs what it owes.** `Flow::trigger_debts` withholds a trigger's producers until the path performs the trigger. The same holds for every ambient producer: a flag the path reads that only a purchase, a disarm or a trap's payload makes is a debt, paid by the path performing that producer's act at the first step its gate holds, and credited from there. The rule is the object class's, not the trigger's: one debt walk over every producer. Direction: a path credited at the ground with a flag nobody's step produced now carries the step, or is refused by the code that already refuses a flag nothing produces or a place nobody reaches; it can turn a campaign red and cannot let one ship. The exported path gains a step only of a kind it already has; if the round finds an act with no step kind, it stops and reports.

## 14. The first build, and what is carried from it **[authored]**

`origin/refactor/pure-checks` built ADR-0040 once, on the tree of `956511278`. **The cut starts fresh from `main` and carries its ideas; the branch is not merged.**

- **What moved under it.** `main` is 644 commits past the merge base: 1,155 files, 118,000 lines added; under `crates/delvec/src/compiler/`, 171 files and 38,143 lines added, 39 of them new modules. The two files the first build rewrote are the two that moved most where it matters: it changed `emit/mod.rs` by 836 added and 685 removed lines and `emit/routes.rs` by 1,410 and 1,426, and `main` has since added 487 and 160 lines to them. A trial merge (`git merge-tree --write-tree origin/main origin/refactor/pure-checks`) conflicts in 5 files; in the two emission files, 13 conflict regions spanning 1,410 lines. Step 7 changes both again (49 and 215 lines).
- **What a clean merge would hide.** Every producer `main` added to `emit_all` since — the campaign's own writes, the closure of what blocks do, the dispense acts, the solid bodies' frames, the entry atoms, the signal writes, the plays, the trial packs, the content shipped into the tree — entered as code that derives and judges in one call, outside the bench the first build made. The first build's count (33 producers, 21 sharing a function or a refusal with a judgement) is of a tree that no longer exists.
- **What this spec builds differently.** A check there is a closure that captures by shared reference, so nothing records what it read and no key can be formed (§2, §10). Four judgements are sealed at their call and still computed in a look build; two derivations take a flag saying whether to judge; the plan's refusals are not separated and a look build can end in an internal error; one line of the player tree reads the proving tree. §2 and §3 remove each.
- **What is carried**, as text to start from and never as a merge: the shortfall (`Derived<T>`) and its twelve first sites; `tests/it/look.rs`; the six-shape agreement test; the chronicle's choice lines; the staging gate's look refusal with its four tests, the `look` component of the image key and the Dockerfile's refusal; the method of the enumeration — every argument of every writer of the player tree traced to the statement that produces it; and the seven perturbations its closing commit lists.
- **Its measurements**, as evidence of what was true on that tree (`1a549b98a`, one host, release binaries, `/usr/bin/time -l`): the gallery primary 67.07 s proven and 5.47 s as a look; the town 1,312.93 s proven and 148.38 s as a look; the proven builds' player trees byte-identical to the base's.

## 15. Where this is unsound, stated plainly

1. **A read that does not go through `Reads`** — a process-wide cell, an environment variable, a file opened directly — is not in the trace, and a pass can be kept across a change to it. `nav::set_bank_cap` is such a cell at the ground, and is safe only while it changes how long a closure takes and never its answer. Direction: it can let something ship. The probe corpus of §10 and the cold release build are what meet it.
2. **A fingerprint that omits a field** has the same effect. The derive macro covers every field; a field marked to be skipped is a hole, and a test lists every skip with its reason.
3. **A kept pass is a pass of an earlier process.** If a check is not deterministic, cold and kept can differ; the cold-equals-kept test is over fixtures and proves nothing about a campaign it did not build.
4. **A look build of a campaign with shortfalls is a different delve** from the one the documents declare.
5. **The reading of the kinds is one judgement a code.** A code read as `report` that judges a claim stops refusing. The cross-check with M2 lists every difference, and the twelve protection codes and the families §7 fixes are held by a test, not by the reading.

## 16. Numbers the implementation needs

- **`dsl_version`**: one, for `world.intents` (§8).
- **DW codes**: none fixed. One for each arm split out of a code with two kinds (§7): the count is the output of the reading round (§17, round 1), `DW0354` being one, and is handed before round 2.
- **`critical-path.json` format**: none. §13 adds steps only of kinds the path has.
- Not the planner's: the store's and the proof ledger's own format marks, and `validation/craft-report.json`'s.

## 17. The implementation cut

One feature branch, `feature/checks-only-read`. Each round keeps its own branch and enters by a local merge. At most three run at once. Rounds 2 to 9 start from the feature branch, which carries step 7 from `main`; **round 1 can start before it**: it reads the catalog and writes one new file.

1. **The reading** (Opus; before step 7). Every code read against §7's tests. Output: `crates/dsl/data/dw-kinds.tsv` — code, kind, claim or intent, one line of reason, M2's reading where M2 has the code — and the vocabulary of intents. Proof: one row for each of the registry's codes, the count equal to `delvec codes`'; every difference from M2 listed with its reason; the codes with two arms listed; the census by kind and the list of loosened codes in the commit body.
2. **The kinds declared** (Sonnet; first after step 7, alone). `Kind` in `crates/dsl/src/diagnostic.rs`; every `dw_code!` rewritten from the table by a scripted replacement that asserts its match count; the split codes; `delvec codes`; `Subject` removed; the table deleted, the declaration being its home. No outcome changes yet. Proof: the census equals round 1's; a test holds the twelve protection codes and the three families; `check-dw-codes.py` green.
3. **The bench and the two trees** (Opus; with 4 and 5). `compiler::check`; `emit_all` and `prove_world` rewritten as derivations, emission and registered checks; shortfalls and underivables; the plan's cells; the quota; `--look`; `manifest.json`. Files: `crates/delvec/src/compiler/check.rs`, `emit/` (`mod.rs`, `routes.rs`, `proofs.rs`, `manifest.rs`, `packtest.rs`, `trap.rs`, `wave.rs`, `server.rs`, `branch.rs`), `plan/mod.rs`, `chain.rs`, `edit.rs`, `light.rs`, `holders.rs`, `stake.rs`, `nav/{npc,actor,lane,party,checkpoint}.rs`, `cli/campaign.rs`, `main.rs`, `tests/it/look.rs`, `docs/reference/compiler.md`. Proof: the look test; the gallery primary's and every fixture's proven tree byte-identical to the merge base's but for the delve's quota line where a PackTest function was the longest chain, each such file listed; each perturbation of criterion 3 red.
4. **Where a body can be** (Opus; with 3 and 5). Files: `nav/world/`, the 21 files of §6, `click.rs`, `tests/it/click_agreement.rs`. Proof: the six-shape agreement with its counts; the visibility of the predicates; each of the 47 sites with what it meant and its direction; the gallery primary's tree against the merge base's, every difference attributed.
5. **The two latent items** (Opus; with 3 and 4). Files: `flow.rs`, `plan/path/triggers.rs`, `emit/manifest.rs` (the exported path's writer; round 3 adds one field to the manifest's in the same file), the chronicle's writer, `harness/` where a new step is performed. Proof: the chronicle test of the first build; a fixture whose path owes a flag to a purchase carries the purchase; the gallery's exported paths against the merge base's, every difference a step of §13.
6. **Outcome by kind, the report, the intents** (Opus; after 2 and 3, with 7). Severity computed; `validation/craft-report.json`; `world.intents` with its `dsl_version`; the gallery's declarations and probes; the build's lines; `--json`. Proof: for every loosened code, a fixture that refuses with the intent declared and reports without it; the gallery coverage gate green.
7. **The store** (Opus; after 3, with 6). `Reads`' recorder, fingerprints, traces, demanded facts for the reach closures, `.out/proofs/`, the proof ledger, `--cold`, the reach bank's default for `delvec build`. Proof: `tests/it/proof_store.rs`; the unsound shapes of §15 each planted and each red.
8. **Narrowing, and the gallery from the store** (Opus; after 7, with 9). The projections criterion 13 needs; the coverage gate building probes from the primary's store. Files: `compiler/check.rs`, the checks narrowed, `tools/ci/check-gallery-coverage.py`, `tools/ci/gallery-build.py`. Proof: criterion 13's four edits; the gate's kept count; the shards' wall times before and after.
9. **The tools and the pages** (Sonnet; after 6 and 7, with 8). §12's scripts, their tests, the skill pages, the reference pages. Proof: `tools/tests/test_staging_gate.py` with the look and `--cold` cases; the delve image over a look tree, refused, and over a proven tree, built; `check-skill-page.py` green.
10. **Closing** (Opus; last). On the assembled branch: the whole suite with `--no-fail-fast`; the gallery ladder with the baseline regenerated once and every row attributed; the measurements below; ADR-0040 finalised against what was built and ADR-0041's lines re-read.

## Acceptance criteria

Checked against `c1791207c`: none holds there except where a criterion says a part does. Each states what it binds to.

1. **The table of trees.** Every path a build of the gallery and of each fixture campaign writes is classed by `tree_of`, and the test fails on an unclassed path. Binds to every output path of those builds, the count printed.
2. **The trace.** A committed table lists every argument of every writer of the player tree with the derivation that produces it, and a test fails when a writer's signature and the table differ. Binds to every writer of the player tree, the count printed; no row names a check.
3. **A look tree is the player tree.** `tests/it/look.rs` over every fixture campaign and the gallery primary: equal file for file, zero exceptions; the look manifest carries `look_only: true` and no proving path. Each of these makes it red: an emitter run only when checks run; a derivation that returns less when no check runs; a check that writes a player path; the delve's `load` measured over the PackTest pack. Binds to the fixtures and the gallery, the counts of player files compared and of proving files absent printed, neither zero.
4. **A check captures nothing.** Every entry of the bench is a function item of the one signature, which names no player tree; a test over `Plan`'s definition finds no `OnceLock`, `Cell` or lock among its fields. Binds to every registered check, the count printed, and to every field of `Plan`.
5. **A shortfall is refused where it was.** For each derivation that records shortfalls, a fixture that has one is refused by the proven build with the code and message it has at the ground, and built by `--look`, which prints its count. Binds to every such derivation, the count printed, not fewer than the twelve of §14.
6. **No look build ends in an internal error.** Every committed campaign document set `delvec validate` refuses — the negative fixtures and the 419 gallery probes — is built with `--look`: the exit status is 0 or a diagnostic's tier, never the internal one. Binds to those document sets, the count printed.
7. **One answer to where a body rests.** The six-shape agreement is green and prints, for each shape, the courses asked and those that produced its state, none zero; `is_standable` and the predicates of §6 are not nameable outside `nav::world`. Planting a second answer in any one reader reds it. Binds to six shapes and to every reader the test names.
8. **A click stands where a body rests.** `click_agreement.rs` runs over the shared generator, and a stance on a fence top a body perches on is offered, where at the ground it is not. Binds to the generated cases, the count printed.
9. **Every code has a kind.** `delvec codes` prints a kind for every code; the census sums to the registry's count; the twelve protection codes are `protection`; `DW1011`, `DW1063` and every code of the two other families §7 fixes are `claim`. No `Diagnostic::warning` and no `Subject` remain. Binds to every declared code.
10. **The outcome is the kind's.** For every code that refuses at the ground and is `report`: one fixture is refused with its intent declared and exits 0 with a row in `validation/craft-report.json` without it; the two builds' player trees are equal. For every other code that refuses at the ground, its existing refusing test is unchanged. Binds to the loosened codes, the count equal to the list in round 2's commit.
11. **An intent binds.** Every member of the vocabulary is declared in the gallery and has one refusal probe; a declared intent whose checks judge zero objects passes and prints its zero. Binds to every intent.
12. **Cold equals kept.** §10's test: three equal trees, the second build runs zero checks. Binds to every fixture campaign and the gallery primary.
13. **A round runs what moved.** On the gallery, from a store a cold build left: with no edit, zero checks run; with one dialogue line changed, no check that read a world section runs; with one `content/` function changed that writes no fact of the proof model, no check that read a world section runs; with one block changed in a place no path crosses, the reach closures whose sections exclude it are kept. Each edit's `proofs:` line and the ledger's moved fact are recorded. Binds to four edits and to the checks that read a world section, their count printed, not zero.
14. **A wrongly kept pass is seen.** With the store's verification made to accept every trace, the coverage gate is red on its first build-refused probe. As built, every probe is refused with its code from the primary's store and the kept count is not zero. Binds to the probes a build refuses.
15. **The gate.** `staging-gate.py` refuses a look tree in one line before any row, and overrides it under `--stage-anyway` with one `OVERRODE` line; with `--cold` it refuses a ledger that shows a kept check; its token carries the reports by intent and `proven.checks`. `playtest-server.sh --stage-anyway` invokes `delvec build --look`. The delve image refuses a look tree. Binds to the cases of `tools/tests/test_staging_gate.py` named for each.
16. **The latent items.** A story world's choice that completes no objective is a dated line; a path that owes a flag to a purchase, to a disarm and to a trap's payload performs each. Binds to one fixture each.
17. **The pages.** `check-dw-codes.py`, `check-diagnostic-messages.py`, `check-gallery-coverage.py`, `check-skill-page.py`, `check-reference-versions.py` and `check-required-contexts.py` are green; `docs/reference/compiler.md` states the bench, the two trees, the kinds, the report and the store.

### Against the closing head

Each criterion read against the tree the feature merges from. **Met** names what holds it; a **debt** is a criterion the implementation does not yet satisfy, with its measurement. No criterion is loosened.

1. **Met.** `tests/it/look.rs` classes every path a build of the gallery primary and of each fixture campaign writes through `check::tree_of`, red on an unclassed path, and prints the count.
2. **Met.** `tests/it/bench_trace.rs` (`every_argument_of_the_player_trees_writer_is_traced_to_a_derivation`) holds the committed table to every writer's signature, both ways.
3. **Met.** `tests/it/look.rs` (`every_fixture_campaigns_look_is_its_player_tree`, `the_gallery_primarys_look_is_its_player_tree`); its four perturbations are red (round 3).
4. **Met.** `tests/it/bench_trace.rs` (`every_check_is_a_function_item_and_the_plan_holds_no_cell`), over the 175 registered checks and every field of `Plan`.
5. **Debt: 16 of 17.** Every derivation that records shortfalls has its fixture, refused proven with the shortfall's code and words and counted by `--look` (`tests/it/look.rs`, one test a fixture, `a_gallery_shortfall_is_refused_where_it_was_00` to `_09`, held to the table by `every_shortfall_fixture_has_its_test`), but `build/links-taken`. The shortfalls it records are the relinked plan's (`Plan::relinked`), and no committed piece or document produces a relink that falls short. The first walk's refusal, which `with_links_taken` drops (`take_links(..).unwrap_or_default()`), is not that shortfall and is not the defect: the walk proof (`world/critical-path`, through `route_with_links`) refuses the same leg under the same code and words, as at the ground; recorded as a shortfall too, one leg would be refused twice.
6. **Met.** `tests/it/look.rs` (`no_look_build_of_a_refused_document_ends_in_an_internal_error`, `no_look_build_of_a_gallery_probe_ends_in_an_internal_error_01_of_12` to `_12_of_12`, held to every probe by `the_probe_shards_cover_every_probe_once`): every negative fixture and every gallery probe built `--look`, none ending in the internal tier; the probes are split into twelve tests, as the coverage gate splits them, because the sweep as one test outran the partition job's limit.
7. **Met.** `nav/world/reach/agreement.rs` (`every_reader_of_where_a_body_rests_agrees_over_the_six_shapes`); the predicates of §6 are private to `nav::world`.
8. **Met.** `tests/it/click_agreement.rs` (`a_stance_on_a_fence_top_a_body_perches_on_is_offered`, over the shared generator).
9. **Met.** `tests/it/codes.rs`: a kind for every code, the census summing to the registry, the twelve protection codes and the three claim families held; no `Diagnostic::warning` and no `Subject`.
10. **Met: 43 of 43** (round 2's 42 and `DW0724`). The two that waited on `tree/sheets` (`DW0978`, `DW0979`) run in `tests/it/bothways.rs` and report one row each.
11. **Debt: 37 of 38.** Every member of the vocabulary is declared in the gallery; every one but `short-retry` has a refusal probe. `DW0379` counts the walk from a rest point to the deepest beat it governs that is reached without a transport, and no rest point of the gallery governs a walk past 300 blocks (the long hall, its longest, is 206); taking the long hall's porch checkpoint away is refused by `DW0315` first, because the hall is entered by a carry the respawned party cannot walk.
12. **Met.** `tests/it/proof_store.rs`, over every fixture campaign and the gallery primary.
13. **(a) met; (b) and (c) met but for `tree/plays`, a debt; (d) a debt.** On the gallery primary, from the store a cold build left (VM, 32 cores, release `delvec` at `129cf6186`; cold 115.3 s, 139 runs of 125 checks, 86 of them reading a world section): (a) no edit, 9.4 s, 0 ran, 139 kept; (b) one line of dialogue (`dlg.curator.curator-root.opt.0.label`, its `zh-cn` row and the row's `source`), 17.2 s, 28 ran, 111 kept, of the world runs 1 ran (`tree/plays`; moved `plan@seated` 22, `plan` 3, `plan@framed`, `emitted`, `resource`); (c) one line of a shipped function that writes no fact of the proof model (`count/bow.mcfunction`'s particle count), 17.0 s, 13 ran, 126 kept, of the world runs 1 ran (`tree/plays`; moved `player-tree` 9, `inputs` 4); (d) one block in a place no path crosses (`gallery-hall.nbt` (1,1,1), a stone inside the corner wall, carved to air), 108.4 s, 98 ran, 41 kept, of the world runs 84 ran. `tree/plays` reads the world and the emitted bytes together (its trial packs carry each premise's hash over the shipped `content/` files, and its chain measure reads every function), so it runs on any edit that moves the player tree; `tests/it/proof_store.rs` holds (b) and (c) for every other world check. Narrowing it — the premise hashes split from the shipped files' bytes, and a projection of the tree's call chains for `DW0984` — is not built. On the town (`campaigns/foot-of-the-mountain`, content `ce2f5d49d`, the same VM, release `delvec` at `2ff211178`; cold 2,385.4 s, 130 runs of 125 checks, 74 of them reading a world section, store 400,375,446 bytes in 126 files): (a) 749.2 s, 0 ran, 130 kept; (b) one line of dialogue (`dlg.hedda.hedda-morning.opt.0.label` and its one sidecar row), 973.2 s, 27 ran, 103 kept, of the world runs 1 ran (`tree/plays`); (c) does not bind: the town ships no `content/` function; (d) one block no path crosses (`foot-of-the-mountain-harbour.nbt` (4,6,19), an oak plank enclosed on six faces, carved to air), 2,345.0 s, 86 ran, 44 kept, of the world runs 72 ran. A round's floor on the town is the derivations a look runs (578.3 s as a look): (a) at 749.2 s is that floor and the store's reading, so a round that moves nothing costs 31% of cold. (d) is the debt `55d950b70` measured: every world fact is fingerprinted whole, and `build/edit-batch` judges each batch over the whole edited world, so no world read by section keeps what a block edit costs.
14. **Met.** With `Checks::first_moved` accepting every trace, the coverage gate is red on its first build-refused probe (shard 1 of 12, at `1f698da07`). As built: 127 of 442 probes reach a build from the primary's store, every probe is refused with the code it names, and their builds kept 1341 and ran 5949 of 7290 checks (`check-gallery-coverage.py` whole, VM, debug `delvec` at `815389ce0`).
15. **Met.** `tools/tests/test_staging_gate.py`, `tools/creator/playtest-server.sh` and `validation/Dockerfile.delve`, with their cases (round 9).
16. **Met.** `tests/it/branch.rs` (`a_story_worlds_choice_that_completes_no_objective_is_a_dated_chronicle_line`) and `tests/it/act_debts.rs` (a purchase, a disarm and a trap's payload, one fixture each).
17. **Met.** `check-dw-codes.py`, `check-diagnostic-messages.py`, `check-skill-page.py`, `check-reference-versions.py` and `check-required-contexts.py` green on this head; `check-gallery-coverage.py` as criterion 14; `docs/reference/compiler.md` states the bench, the two trees, the kinds, the report and the store.

## Measurements this spec states, and who owes them

Each is written into the commit body of the round named, with its instrument by exact revision, on one host with nothing else of the round running, release binaries.

| Measurement | Owed by |
|---|---|
| The census of codes by kind, the count loosened, the count split, and every difference from M2 | round 1; restated by round 2 from `delvec codes` |
| The count of checks on the bench, and of producers in criterion 2's table | round 3 |
| The gallery primary and the town: wall time and peak memory of a proven build at the feature's merge base and at the closing head, and of a look build at the closing head; the town at one content revision that builds at both, handed by the planner | round 10; round 3 for the gallery's look |
| Per check on the town, its wall time (`DELVEC_PHASE_TIMING`), ranked: what round 8 narrows first | round 7 |
| The four edits of criterion 13 on the gallery and on the town: checks ran and kept, wall time against the cold build | round 8; round 10 for the town |
| The coverage shards' wall times before and after the probes build from the store | round 8 |
| The store's size on the gallery and on the town | round 7; round 10 |
| The 47 sites of §6 with their directions, and the count whose answer changed | round 4 |
