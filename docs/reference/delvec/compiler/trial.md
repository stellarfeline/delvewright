# `delvec::compiler::trial`

The reference page for `crates/delvec/src/compiler/trial/`: the diagnostics-catalog row of every DW code this module declares. The catalog's shared rules are in [`compiler.md` §5](../../compiler.md#5-diagnostics-catalog).

A trial (spec-0149) is one run of one play on the pinned game, by one PackTest test body on a server of its own. This module holds the table of what makes each step kind on the pinned server (`trial::form`: a command form, or the reason no trial can make the input), the instrument a trial runs on (`trial::INSTRUMENT`, held to `versions.toml` by a test and by `validation/check-versions.sh`), and the generator (`trial::pack`): for every play the build performs, a datapack under `trials/<kebab>/` (namespace `dw_trial`, the test `dw_trial:<kebab>`) generated from the play's first performance, the path in front of it (`plan::stages`, whose lines `plan::establish` writes, the writer the campaign mechanism test shares) and the world the build holds there, and `validation/trial-plan.json`, whose rows carry each pack's `trial_sha256`, the `key` a verdict is kept against, the timeout, how each step is made, the watched boxes and the line table that maps each failing line of the test to a code, an arm and a step. Every generated line passes the one command-tree walk, its PackTest lines read through `trial::pack::stand_in`; each pack's helpers are measured by `DW0984` beside the shipped datapack. `delvec build` starts no process: the build prints `trial packs: P of N play(s) — …` and writes the packs; running them is `delvec trial`'s.

## Diagnostics

### DW1164 — a step no trial can perform (`compiler::trial`; error; exit 1)

| Code | Meaning |
|------|---------|
| `DW1164` | **A performed step no trial can perform** (spec-0149 §4), validation tier, over every performed step of every play, at `/content/plays/<i>/steps/<j>`: a `use-item` held `for` ticks (no command releases a held use), or a `jump` between a `mount` and its `dismount` (the test body's jump is its own, never the vehicle's). The message names the arm and the remedies: grant the step where its kind may be granted, have the content answer an input a trial can make, or rest the claim on a condition the engine derives. `compiler::trial::check` raises it from `delvec validate`. Each arm is an open capability gap, a row of `docs/playtest-findings.json`. Asserted by `crates/delvec/tests/it/trial_pack.rs`. Proven live by the gallery probes `a-bow-held-and-loosed` and `a-jump-in-the-saddle`. |

### DW1168 — the play did not do what it states (`compiler::trial`; error; exit 2)

| Code | Meaning |
|------|---------|
| `DW1168` | **The play did not do on the pinned game what it states** (spec-0149 §13), a verdict of `delvec trial` over the one play tried: `then` not held within `within` + 1 ticks of the last step, the row naming that step (and PackTest's sentence the first input the game did not take, where one was not, as an observation and never as the cause), a stated `yields` not held in its window, a stack a step names in no slot, a `mount` that did not seat the body or a `dismount` that did not unseat it, or the body died. The line table of `validation/trial-plan.json` maps each such line to this code, its arm and its step. Asserted by `crates/delvec/tests/it/trial_pack.rs`. Proven live by the gallery's trial probes `a-creature-poured-by-hand` (the outcome not held after the pour, the pour not taken) and `a-yield-the-game-does-not-give` (the yield arm), judged by the `gallery trials` job. |

### DW1169 — a watched cell changed (`compiler::trial`; error; exit 2)

| Code | Meaning |
|------|---------|
| `DW1169` | **A watched cell changed that no input sets and no write of the engine reaches** (spec-0149 §5), a verdict of `delvec trial` over every compared cell of the one play tried: after the outcome held, a cell of a step's watched box (its stance and target grown by two) differs from its strict copy, less an entry's own, the engine's own and a block entity's. The engine's own are the cells a write of the bundle that answers the play can lay, spelled as the engine's verb (`plan::effect_writes`) or as a campaign line a `run` in the bundle reaches, its declared frames included (`authored::space::Account::boxes_under_run`, spec-0148 §4.2), and every cell of a gate region a clock owns. One line a cell, so the failing line names the cell. Asserted by `crates/delvec/tests/it/trial_pack.rs`. Proven live by the gallery's trial probe `a-slip-dropped-on-a-plate-nobody-named`. |

### DW1170 — the condition already held (`compiler::trial`; error; exit 2)

| Code | Meaning |
|------|---------|
| `DW1170` | **The `then` condition held before the first step** (spec-0149 §3, phase 6), a verdict of `delvec trial` over the one play tried: the play is not what brings it about. Asserted by `crates/delvec/tests/it/trial_pack.rs`. Proven live by the gallery's trial probe `a-play-toward-what-already-holds`. |

### DW1177 — the state the build proved was not established (`compiler::trial`; error; exit 3)

| Code | Meaning |
|------|---------|
| `DW1177` | **The state the build proved was not established on the server** (spec-0149 §3, phases 5, 7 and 8), not a verdict on the play: the body dead, not in adventure, in a cutscene or still under the cover it had while the stage was set, a `given` term, an item a step names, a `stands` cell, an act's target (whole until an earlier step of the play made an input on it, then by its id and what that input does not set; a target an effect of the play laid otherwise is this arm too, since the act was proven on the block in front of the play), or a watched cell that changed over the control interval with no input. The engine's or the machine's; the premise is left as it was. Asserted by `crates/delvec/tests/it/trial_pack.rs`. |

### DW1178 — the trial did not run as planned (`compiler::trial`; error; exit 3)

| Code | Meaning |
|------|---------|
| `DW1178` | **The trial did not run as planned** (spec-0149 §13), not a verdict on the play: the delve did not load in the test's time (the `await` on `#placed`), a pack's files do not hash to the plan, the plan and `validation/plays.json` disagree, the instrument observed is not the plan's, the server refused a resource at load, or the run ended with no verdict. Asserted by `crates/delvec/tests/it/trial_pack.rs`. |
