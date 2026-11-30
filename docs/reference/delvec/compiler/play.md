# `delvec::compiler::play`

The reference page for `crates/delvec/src/compiler/play.rs`: the diagnostics-catalog row of every DW code
this module declares. The catalog's shared rules are in [`compiler.md` §5](../../compiler.md#5-diagnostics-catalog).

A play (spec-0147) states what a campaign's own content does: the player's inputs, from a `given` the story attains, to a condition the content keeps. An opaque condition a play's `then` names is **stated** ([`condition.md`](condition.md)), and the proofs lean on it where a step waits on it — a `when` objective at its step, a `when` trigger the path performs as an act. Where each exported path performs each play is the flow model's (`Flow::play_debts`, [`flow.md`](flow.md), *Plays*): in front of each step that waits on a stated condition, the first play in `plays[]` order whose whole `given` holds there. This module judges what follows.

## Diagnostics

### DW1161 — a play no exported path performs (`compiler::play`; error; exit 2)

| Code | Meaning |
|------|---------|
| `DW1161` | **A play no exported path performs** (spec-0147 §4.2), analysis tier, over every `plays[]` entry whose `then` is stated, across the exported critical path and every coherent story world's path, at `/content/plays/<i>`: nothing waits on its condition (no `when` objective, no `when` trigger), or at every step a path owes it another play pays first or its `given` does not hold. The message names which, with the steps that wait and the plays that pay. Withheld while the critical path is not walkable (`DW0201`, `DW0204`). `compiler::play::judge_performances` raises it from `analyze`, beside the `DW0204` it raises for a `when` trigger a path performs that no play performable in front of it pays (naming the step, the trigger, the condition, each play and the term of its `given` that does not hold). Asserted by `crates/delvec/tests/it/play_story.rs`. |
