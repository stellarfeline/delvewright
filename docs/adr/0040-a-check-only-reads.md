# ADR-0040: A check only reads — emission never takes a check's result, one entry point answers where a body can be, and a look build runs no check

- **Status**: Accepted
- **Date**: 2026-11-17
- **Source**: a reading of `compiler::emit` (`emit_all`, `prove_world`, the proof helpers) against three lines of the constitution — *one question, one implementation*; *a check confirms intent, it never restricts*; *a round rebuilds and re-tests only what it changed* — on `main` at `c1791207c`, and a first build of the separation on a tree of mid-November, whose measurements spec-0151 §14 records.
- **Supersedes**: nothing.
- **Related**: ADR-0041 §4.8 and §4.9 rest on this record: a check that reports cannot change the tree, and a proof can be keyed by what it reads, only once no emitted byte is written from a check's result. spec-0151 is the specification of both.

## Context

`delvec build` is one function, `emit_all`, in which the judgements of a build and the writing of its bytes are interleaved, and the bytes are written from what the judgements return. At `c1791207c` the world block (`prove_world`) hands the emitters the NPC and actor walks, the wave seats, the lane routes, the payload plans, the stake table and the pulse rows out of the same calls that refuse a build; the strike locks and each assembly's `view_range` come out of proofs' bindings; a trap's dispense act, the relight fixtures, the links a route takes and the frames a campaign's own content lays are each produced by a call that also refuses; eight cells of the plan are filled late, through a shared reference, by whichever pass reaches them first; and the command quota the delve's own `load` states is measured over a tree that already holds the PackTest pack. Four things follow.

- A check cannot be removed, skipped, reordered or made to report without asking whether the datapack is still written the same: a judgement and a derivation share a function, so the answer is found by reading it.
- A check's verdict cannot be kept from one build to the next: nothing says what a check read, because it reads whatever its function has in hand.
- A build made to be looked at pays for every proof of a build made to be shipped.
- "Can a body stand, cross or reach here" is answered by the reach graph and, beside it, by a narrower predicate (`World::is_standable`) that callers outside the graph's module combine in their own ways.

## Decision

### 1. Three kinds of work, and what each may read

- A **derivation** computes a fact the bytes are written from, or a fact a check reads: a seat, a route, a range, a placement, a reach closure. It reads the campaign, the pieces and other derivations. It judges nothing.
- **Emission** writes the player tree from the campaign and the derivations, and from nothing else.
- A **check** judges what was declared against the derivations and the emitted bytes. It yields a verdict, findings, binding lines and files of the proving tree. Nothing a check yields is read by a derivation or by emission.

A derivation falls short in exactly two ways, and neither is a judgement.

- **A shortfall.** It derives part of what was declared — a wave with fewer cells than mobs, a walk with no route — returns the part it could derive, and records what is missing. A check reads the shortfall and refuses it, with the code and the words the refusal has today. Emission writes from the part derived.
- **Underivable.** Its input gives it nothing to derive from: a name that resolves nowhere, a layout with no solution. It stops the build with a diagnostic of the validity kind, in every build, a look build included. A derivation raises no diagnostic of any other kind.

### 2. Two trees

A build writes two trees, and one table in the compiler says which a path belongs to.

- **The player tree** is what a player's server runs and a player's client loads: `datapack/`, `server/`, `creator-datapack/`, `resourcepack.zip`, `SKINS.md`. Only emission writes it.
- **The proving tree** is everything a build writes to be judged by: `validation/`, `packtest-datapack/`, `trials/`, `critical-path.json`, `render-plan.json`. Only checks write it.

`manifest.json` indexes both and is written once the last check has returned. No player file is computed from a proving file: the PackTest pack states the command quota its own functions need, in its own `load`, and the delve's `load` states the player tree's need alone.

### 3. The separation is held by types

`compiler::check` owns the types a build's work is written with.

- `Derived<T>` is a derivation's result: the value, and the shortfalls, which only a check can take out.
- A check is a function item, `fn(&Reads, &mut Sink) -> Verdict`, registered on the bench (`Checks`) with its id and the codes it can raise. It is not a closure: it captures nothing, so every fact it judges it asks of `Reads`.
- `Reads` hands a check the facts — derivations and player files — and records each one it hands, with the fact's fingerprint. What a check read is therefore known when it returns.
- `Sink` is where a check writes: a finding, a binding line, a file of the proving tree, and what it keeps for a later check, which that check asks of `Reads` like any fact. Emission is handed the player tree and no `Sink`.
- The plan holds no cell that is filled after it is built. A value the plan carried in such a cell is a derivation's result.

A function that derives and judges in one pass is split into a derivation and a check. No type lets a judgement ride inside a derivation, and no flag tells a derivation whether to judge.

What the types do not hold is held by one test: every fixture campaign is built both ways, and the look build's tree equals the proven build's player tree, file for file. A check that came to write a player byte, or an emitter that came to run only when checks do, makes the two differ.

### 4. A look build

`delvec build --look` runs parsing, the derivations and emission, and no check: the bench calls nothing, no judgement is computed, no proving file is written. Its manifest carries `look_only: true` and indexes the player tree alone. It prints how many shortfalls its derivations recorded and that nothing refused them. A document a derivation cannot derive from stops it with that derivation's diagnostic, never with an internal error.

A look build is unproven and says so. Staging refuses it before reading anything else, the delve image refuses its tree, and `--stage-anyway` is the one path that builds and serves one.

### 5. Where a body can be, and what a click meets

`nav::World` and its reach graph are the one answer to whether a body rests in, crosses or reaches a cell: the rest relation, the edges out of a state, and the closure. The predicates the relation is made of are private to `nav::world`; a caller outside it asks the relation and cannot rebuild it from parts. An agreement test asks the graph and every reader the same generated courses — dry floor, a step, a water surface, a swim, a body afloat, a flush ledge — and is red on any difference and red when a shape never produces the state it is named for.

What a click meets first (`compiler::click`) is a second question, with its own entry point and its own agreement test. It depends on the first in one direction: the stance a click is made from is a rest state the body question gives it. Nothing in `nav::world` asks `compiler::click`.

### 6. Two latent items

- **A choice option's `happening` is a dated line of the chronicle**, whether or not the option completes an objective.
- **The exported path performs the act of every ambient producer it owes a flag to** — a purchase, a disarm, a trap's payload — as it performs a trigger it owes one to. A producer is credited by a path only from the step that performs it.

## As built

spec-0151 builds this record; each section stands as written, and these are where it lives.

- §1 and §3: `compiler::check` owns `Derived<T>`, `Shortfalls`, `Underivable` (which takes a validity code only), `Check`, `Reads`, `Sink` and the bench, `Checks`; the registry, in the order the checks run, is `compiler::emit::bench::REGISTRY`, and each check lists the codes it raises, a raise it does not list stopping a build of the test profile. The plan's own refusals are shortfalls it derives past, refused by one check (`plan/shortfalls`).
- §2: `compiler::check::tree_of` is the one table; `PlayerTree::put` refuses a proving path and `Sink::put` a player path.
- §3's one test is `tests/it/look.rs`, over every fixture campaign and the gallery primary.
- §4: `delvec build --look`; `tools/creator/staging-gate.py` and `validation/Dockerfile.delve` refuse a look tree, and `tools/creator/playtest-server.sh --stage-anyway` builds one.
- §5: the predicates of the rest relation are private to `nav::world`; the agreement tests are `nav/world/reach/agreement.rs` and `tests/it/click_agreement.rs`, over one generator of courses.
- §6: `flow::JournalStep` and the chronicle's dated choice lines; one debt walk over every producer, `flow::Flow::act_debts`, which `plan/path/triggers.rs` pays.

## Consequences

- A check can be deleted, reordered, made to report or kept from an earlier build, and the player tree cannot move: the compiler refuses the program in which it could, and the look test reds on what the compiler cannot see.
- A look costs the derivations and the emitters.
- A look build of a campaign with a shortfall writes less than was declared — a wave short of its mobs, a walk not taken — and says how many shortfalls it left unrefused. That is what unproven means.
- The delve's own `load` states a smaller quota than it does at `c1791207c` wherever a PackTest function was the longest chain: the shipped delve no longer carries a number sized to its tests.
- The second latent item changes what a proof asserts and can turn a campaign red: a path that owed a flag to an act nobody performed is no longer credited with it.

## Revisit triggers

- A derivation that only checks read shows in a look build's wall time: it is made to run on demand.
- A refusal of the underivable kind stops a look someone needed: the derivation is made to derive around it, and the refusal becomes a shortfall.
- A proving file turns out to be read by a served world.

## Sources

- **Cited.** The constitution's *one question, one implementation*, *a check confirms intent; it never restricts*, *a look is short* and the tiered-testing line. The separation of a pure, tracked function from the effects around it as the precondition for keeping its result: A. Mokhov, N. Mitchell and S. Peyton Jones, "Build systems à la carte", ICFP 2018 (`docs/reference/keyed-proofs.md`).
- **Authored here.** The two ways a derivation falls short; the two trees and their one table; a check as a function item that reads only through a recorder; the look build as the proof of the separation; the direction of the dependence between the two questions.
