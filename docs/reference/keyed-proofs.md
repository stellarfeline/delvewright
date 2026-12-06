# Keying a proof by what it reads: established practice

The question: when `delvec build` has proven a campaign once, which of its proofs must run again after an edit, and how is that decided without ever keeping a verdict the edit falsified. This page is what established practice answers. Each rule states whether it is **cited** (with its source and whether the source was read for this page) or **authored** (a decision the engine makes on top of the sources). The engine's own design is spec-0151 §10; this page holds only what that design rests on.

The gap this fills: ADR-0041 §4.9 states that each proof is keyed by the hash of what it read, and names no way of knowing what a proof read, no rule for when a kept verdict stands, and no test of either.

## Sources

| Short name | Source | Read for this page |
|---|---|---|
| *à la carte* | A. Mokhov, N. Mitchell and S. Peyton Jones, "Build systems à la carte", *Proc. ACM Program. Lang.* 2 (ICFP), article 79, 2018 | the paper's text, §2 to §4 |
| *rustc guide* | The Rust compiler development guide, "Incremental compilation in detail", <https://rustc-dev-guide.rust-lang.org/queries/incremental-compilation-in-detail.html> | the page |
| *salsa book* | The salsa book, "Algorithm", <https://salsa-rs.github.io/salsa/reference/algorithm.html> | the page |
| *Bazel caching* | Bazel, "Remote caching", <https://bazel.build/remote/caching> | the page |
| *Bazel hermeticity*, *Bazel sandboxing* | <https://bazel.build/basics/hermeticity>, <https://bazel.build/docs/sandboxing> | each page |
| *Shake* | N. Mitchell, "Shake before building: replacing Make with Haskell", ICFP 2012 | not re-read; cited through *à la carte* §2.3 |
| *pluto* | S. Erdweg, M. Lichter and M. Weiel, "A sound and optimal incremental build system with dynamic dependencies", OOPSLA 2015 | not re-read; cited by title |
| *Adapton* | M. Hammer, K. Phang, M. Hicks and J. Foster, "Adapton: composable, demand-driven incremental computation", PLDI 2014 | not re-read; cited by title |

All are ideas only: no code of any is ported (`docs/ACKNOWLEDGEMENTS.md`).

## The terms

A build system is a **store** of values by key, a **task** per key that computes its value from other keys, a **scheduler** that decides the order tasks run in, and a **rebuilder** that decides whether a task must run or its stored value stands [cited — *à la carte* §3.1, §4.1, §4.2]. The paper's rebuilders:

- a **dirty bit**, or a modification time: a task runs when an input is newer than its output (Make; §4.2.1);
- a **verifying trace**: the store keeps, per key, the hashes of the dependencies used last time and of the result, and the value stands when those hashes are what they were (Shake; §4.2.2);
- a **constructive trace**: a verifying trace that also keeps the result (Bazel, with its action cache and its content-addressable store of outputs; §4.2.3, *Bazel caching*);
- a **deep constructive trace**: keyed by the hashes of the terminal inputs alone (Nix; §4.2.4).

Two properties are named there and used below. A build system is **minimal** "if it executes tasks at most once per build and only if they transitively depend on inputs that changed since the previous build" (Definition 2.1). **Early cutoff**: when a task runs and its result is unchanged from the previous build, the tasks that depend on it need not run (§2.3). Every trace but a deep one supports early cutoff (§4.2.2).

## The rules

1. **A task is a pure function of what it reads.** Every rebuilder above is sound only on this premise [cited — *à la carte* §3.6; *Bazel hermeticity*: given the same sources and settings a hermetic build "always returns the same output"]. The engine holds it for the whole build already (ADR-0006).
2. **What a task reads is either declared before it runs or recorded while it runs.** Bazel declares: an action has inputs, output names, a command line and environment variables, and its hash is taken over them [cited — *Bazel caching*]. Shake, the Rust compiler's query system and salsa record: a task asks for each dependency through one function, which notes it [cited — *à la carte* §2.3 and §3.5 for Shake; *rustc guide*, "A basic algorithm for incremental query evaluation"; *salsa book*]. Recording admits a dependency known only once an earlier one has been read, which the paper calls a dynamic dependency and a monadic task (§3.5); declaring does not.
3. **A read that is not declared or recorded is the defect that keeps a false result.** "Bazel doesn't know if a tool uses undeclared input files", and a change to one "can result in an incorrect incremental build" [cited — *Bazel sandboxing*]; the same page gives this as a reason the sandbox exists. *Bazel caching* lists two live instances as known issues: an environment variable that leaks into an action, and a tool outside the workspace, which is not tracked.
4. **A recorded trace is verified in the order it was recorded.** The Rust compiler's `try-mark-green` checks a node's dependencies in order: a green one is passed over, a red one fails the node, and an unknown one is checked first [cited — *rustc guide*, "Improving accuracy: the red-green algorithm"].
5. **An input is compared by a stable fingerprint of its value.** The Rust compiler computes a 128-bit fingerprint of each query result with a hash that is stable from one session to the next, and persists the dependency graph with those fingerprints [cited — *rustc guide*, "Checking query results for changes: `StableHash` and `Fingerprint`s" and "A tale of two `DepGraph`s"]. A node whose re-evaluation yields the fingerprint it had is green, and its readers do not run: salsa calls the same thing backdating [cited — *salsa book*, "Backdating: sometimes we can be smarter"]. This is early cutoff.
6. **A projection stops a change to a large value from reaching the readers of a part of it.** A cheap query that copies one part out of a large result is re-run when the large result changes, and its own fingerprint decides whether its readers run [cited — *rustc guide*, "The projection query pattern"].
7. **A value computed only on demand has its own trace**, and is shown to stand by verifying that trace, without computing it [cited — *rustc guide*, the red-green section, where an unknown dependency is marked green recursively before anything is re-run; *Adapton*, by title].
8. **The tool is an input.** A tool Bazel does not track gives two users one action hash for two different results [cited — *Bazel caching*, "Bazel does not track tools outside a workspace"]. The engine's reach bank already names each file for the SHA-256 of the running executable (`crates/delvec/src/compiler/nav/world/reach/persist.rs`).

## What the engine takes, and what it does not

- **[authored]** A verifying trace that also keeps its result, in a store beside the campaign: rule 2's recording, rule 4's order, rule 5's fingerprints, rule 8's identity. The result is kept because a kept verdict must print the lines and write the files it printed and wrote the first time.
- **[authored]** Only a pass is kept. A refusal is always raised by a check that ran in this build, so an edit that should turn a proof red and meets a wrongly kept pass shows as a missing refusal, which a test can demand.
- **[authored]** Every read set starts coarse and is narrowed only where a measurement shows its cost. A read set that is too large costs time; one that is too small is rule 3's defect.
- **[authored]** No library is adopted. salsa keeps its memo inside one long-lived process, and the engine is a command that starts and ends; the persisted form the engine needs is the Rust compiler's, which is described and not packaged. The algorithm is implemented from the descriptions cited.
- **[authored]** Checks handed one set of facts run side by side, and their yields are folded in registry order (spec-0152 §7): the order checks are folded in is the order their findings print in, and it stays fixed. Each member reads the kept values and the proving tree as they stood before its group; a member that reads what a member before it yields is not of its group, and the build stops naming both.
- **Not taken.** A store shared between machines (the "cloud" of *à la carte* §4.2.3): one creator, one machine.

## Unsupported, and named as such

- That a trace at the granularity of a world section is fine enough for a one-place edit to leave most reach closures standing. Nothing here measures it; spec-0151's measurements do.
- That salsa has no on-disk form: the page read describes revisions held in one database, and its source was not read.
