# `delvec::compiler::play`

The reference page for `crates/delvec/src/compiler/play.rs`: the diagnostics-catalog row of every DW code
this module declares. The catalog's shared rules are in [`compiler.md` §5](../../compiler.md#5-diagnostics-catalog).

A play (spec-0147) states what a campaign's own content does: the player's inputs, from a `given` the story attains, to a condition the content keeps. An opaque condition a play's `then` names is **stated** ([`condition.md`](condition.md)), and the proofs lean on it where a step waits on it — a `when` objective at its step, a `when` trigger the path performs as an act. Where each exported path performs each play is the flow model's (`Flow::play_debts`, [`flow.md`](flow.md), *Plays*): in front of each step that waits on a stated condition, the first play in `plays[]` order whose whole `given` holds there. This module judges what follows.

**Where a performance stands.** A play's first leg starts where the path's last leg ended — beside a body the party talked to, never in its cell, as the route proof snaps that leg's end (`nav::play`). A body is acted on where the engine stands it at its mark: an NPC and an actor at their marks, a wave's body at its anchor with its first mob's size. The story states of `compiler::presence` are not read: a body the story has moved is proven at its mark, a debt named against spec-0147 §5.3 for the round that reads them. The window an answer box opens is read in front of the `when` step the play is for, whether or not that step stands anywhere (`PathFiring::armed`).

## Diagnostics

### DW1161 — a play no exported path performs (`compiler::play`; error; exit 2)

| Code | Meaning |
|------|---------|
| `DW1161` | **A play no exported path performs** (spec-0147 §4.2), analysis tier, over every `plays[]` entry whose `then` is stated, across the exported critical path and every coherent story world's path, at `/content/plays/<i>`: nothing waits on its condition (no `when` objective, no `when` trigger), or at every step a path owes it another play pays first or its `given` does not hold. The message names which, with the steps that wait and the plays that pay. Withheld while the critical path is not walkable (`DW0201`, `DW0204`). `compiler::play::judge_performances` raises it from `analyze`, beside the `DW0204` it raises for a `when` trigger a path performs that no play performable in front of it pays (naming the step, the trigger, the condition, each play and the term of its `given` that does not hold). Asserted by `crates/delvec/tests/it/play_story.rs`. |

### DW1162 — an act of a play whose click does not meet its target (`compiler::play`; error; exit 3)

| Code | Meaning |
|------|---------|
| `DW1162` | **An act of a play with no stance its click holds from, or whose click meets something other than its target first** (spec-0147 §5.3), build tier, over every act step (`use-block`, `use-body`, `strike-body`, `look`, and the boarding of a `mount`) at every performance an exported path makes. `compiler::nav::play::prove_plays` asks `compiler::click::stance` over the cells the party walks to in the world the path holds at the performance (or `click::meets` from the rider's eye, aboard), in a scene of everything the engine stands, each body where the story has it when the play is made (spec-0150 §3: a `move-npc` or `move-actor` the path fires in a bundle a step dates stands it where its walk ends, a `despawn-npc` or `despawn-actor` takes it away, `plan::path::perform::standing_at`; an act on a body the story has taken away is this code; a `use-block` on the block of a press whose click box stands in every state is a click on that box, `click::own_box`, and any other box in front refuses, as does a press's own box that comes and goes with its state, since nothing says which of the two the use would meet), an actor's answer box set aside only for a `use-body` whose `with` is the tool of a gathered `collect` armed there. The message names the play, the step, the path, the nearest stance tried and what the click meets there (a dialogue box, an answer box, a block, nothing within reach). Asserted by `crates/delvec/tests/it/play_proof.rs`. |
