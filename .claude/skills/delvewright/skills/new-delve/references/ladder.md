# Step 10 — the machine ladder

## Contents

- [Trials](#trials)
- [PackTest and the bot](#packtest-and-the-bot)
- [The written world](#the-written-world)
- [Reading the run report](#reading-the-run-report)
- [Branch runs](#branch-runs)
- [On a red](#on-a-red)

## Trials

**Mandatory, first, when the build states a play.** A trial runs one play on the pinned server with one test body and keeps the verdict in the campaign's `.out/trial-ledger.json`. Run it when the build's `premises:` line shows an untried premise:

```sh
EULA=TRUE delvec trial <campaign-dir> --build "$DELVE_OUTPUT" --engine "$DELVEWRIGHT_ENGINE"
```

Only due trials run; a play whose verdict still matches is kept. On the build that ships, built `--cold` (*Reference: steps 6-8*, *The build that ships*), run `delvec trial … --all`: every play is tried again on that exact build, so every green row is measured on its manifest, which the staging gate's `--cold` asks of each premise.

| Exit | Means | Do |
|---|---|---|
| `0` | every premise tried | go on to PackTest |
| `2` | a premise is red | read its row and repair the campaign (*On a red*, and the quest reference's *The campaign's own content*) |
| `3` | a trial was not judged (`DW1177`, `DW1178`) | the engine's or the machine's, not the play's: read the row; run again only after fixing what it names |
| `4` | a premise is untried (a narrowed run) | run without `--play` |
| `1` | refused before anything ran | rebuild, or supply what it names (Docker, `EULA=TRUE`, `--engine`) |

**Reading a row.** `trial play/<id>: red — DW1168 at steps/2: use-item minecraft:axolotl_bucket: then did not hold in its window after this step; the game did not take every input; awaited condition/<id> within 40 tick(s); the server said: condition/<id> did not hold within 40 tick(s) of step 2; the first input the game did not take was step 2's; log <path>` names the code, the step after which the window opened as you wrote it, what was awaited, whether the game took every input (and, in the game's own sentence, the first it did not take) and the server log. An input the game did not take is an observation, not the cause: the outcome may rest on another step. Then `trial binding: …` counts what ran, and `premises: N stated — t tried, x red, u untried`. A red is never cleared by running it again, editing the ledger or `--stage-anyway`: change what the play reads, and the next run tries it.

## PackTest and the bot

Docker required. Every entry script takes a **`--project <id>`** and it is required everywhere: the validation stack pins no container name and publishes no host port, so the compose project is the only name the stack has, and two ladders with distinct ids run side by side with no lock and no queueing. An entry script invoked without one fails loudly rather than landing in a shared default. Use `dw-<campaign>-r<round>`.

Each script fresh-volumes its own project before and after every run, so a persisted world cannot keep completed objectives completed and fail a "fresh" playthrough for reasons that have nothing to do with the delve.

```sh
EULA=TRUE "$DELVEWRIGHT_ENGINE/validation/packtest-run.sh" --project dw-<campaign>-r1 --output "$DELVE_OUTPUT"
EULA=TRUE "$DELVEWRIGHT_ENGINE/validation/bot-run.sh" --project dw-<campaign>-r1 --output "$DELVE_OUTPUT"
```

Both must exit 0, on the tree built `--cold` when it is the build that ships. Then read `$DELVEWRIGHT_ENGINE/validation/run-out/<id>/run-report.json` — it is project-scoped, so two ladders can never overwrite each other's. Keep its path: the staging gate in step 13 admits only on it (`--run-report`), and only while its `build.manifest_sha256` is the build being staged.

## The written world

**Then the world the server built, against the world the engine models.** Every proof walks the engine's model; this is the one comparison with what the pinned server actually placed (`DW0955`). Mandatory on the build that ships:

```sh
EULA=TRUE "$DELVEWRIGHT_ENGINE/validation/world-save.sh" "$DELVE_OUTPUT" \
    --project dw-<campaign>-r1-world
delvec --prefabs "$DELVEWRIGHT_PREFABS" written-world campaigns/<id> -o .out/written-world
"$DELVEWRIGHT_PYTHON" "$DELVEWRIGHT_ENGINE/tools/ci/check-written-world.py" \
    "$DELVE_OUTPUT" .out/written-world \
    "$DELVE_OUTPUT/world" --record .out/written-world.json
```

`delvec written-world` writes the world the engine models at load from the campaign and `--prefabs` alone — no camera record, no server boot — so a campaign with no `design/cameras.json` walks this step the same way.

The check must exit 0. A red names every cell the server holds differently from the model, by state pair: that is a toolchain bug (the engine's model or emission is wrong), never a campaign to rearrange. Keep `.out/written-world.json` for the staging gate (`--written-world`).

## Reading the run report

- The bot ladder has two labelled stages once the delve has mandatory combat: `critical-path` and `die-retry`. The run's wall-clock budget is derived from the build, scripted deaths included, and printed at the start of the run; set no timeout.
- **Read the `encounters` block every time.** At a combat step the ladder reads the wave's LIVE bodies against what your document declared — count, health, attack damage, armour from the gear, the name over its head — and only then removes them so the run can go on. `muster.failures` is a delve that is not the document: an attribute or a piece of equipment that never reached the body, with the body's own reading beside it. It reds the run, and the fix is in the campaign, never in the ladder.
- **`declared_facts: 0` is the worst case, not the best**: the muster asked the bodies nothing, and the step would have been green whatever you shipped. Report that as **unbound**, never as a pass. `muster: null` means the step never got as far as reading, which is again not a pass.
- **Sculk, watchers and pulses are asserted on the walk, each with its own line.** `[sculk] <walk>: N sensor(s) predicted, N heard; M shrieker(s) predicted, M heard` per leg — a predicted vibration not heard fails the step — and `[sculk] darkness D (E more with a warden in reach), unpredicted shrieks S, warden spawns heard W, undeclared standing U` at the end of every run, where a darkness no declared warden can stand for, a shriek no walk was predicted to set off, or a warden your actors do not declare fails it. `[watch] W watcher(s) in the record, K within reach on the proven path, K asserted …` — a watcher not facing the bot where the route passes in reach fails the critical path; one the path never reaches is named, not failed. `pulse binding: H of N pulse(s) heard at a listening station, S silent at a silent station`, every station a `pulse_stations` row of the run report; a pulse with no station reads `not_heard: no station`, never a pass. What each asserts: `$DELVEWRIGHT_ENGINE/docs/reference/playtest-methodology.md`.
- **Read the `plays` block every time the build states a play.** The bot makes every step of every play the way a player's client does — walks to the stance, turns, holds, sends the input — and reads the play's `then` on the server after the last step. Mandatory checks, each a number from the report: `plays.on_path` is the number of plays on the path walked, and `plays.performed` must equal it with `plays.failed` zero. Each row lists every step with the word it ended in: *performed* (the game's state shows the input taken), *received* (the server acknowledged it), *sent* (nothing to read back), *granted* (the step says so), *failed*, or *not made* after a failed one. A row with `verdict: failed` carries a `finding` with its class, its step and what was read: repair or record it by *Reference: when something goes red*, *A play the bot performed is red*.
- **A performed play is neither tried nor proven.** The build proves the play's claims; the trial tries its premise; the bot only shows that a client on the shipped server made every input and the `then` then held, once, from the state the walk left. Never cite a performed play as a tried premise, and never treat a red trial as cleared by a green bot.
- **The staging gate joins the two** (step 13): a tried premise the bot performed is admitted; a tried premise the bot failed is refused naming the finding's class and step; a red or untried premise is refused whatever the bot did, a performance clearing no red and trying no premise.
- **Engine verbs are inputs too.** A reach, a press, a trigger, a lapse, a `when` objective's rows, a ride and a gathered use on a body are made by the same performer, counted under `verbs` (`performed` must equal `on_path`, `failed` zero) and `inputs`. Every run prints `input binding: I input(s) of P perform step(s) — …; plays: p performed of n on the path; verbs: v performed of w`. A ride is `mount`, `go` aboard and `dismount` inputs; a step that failed names what the server held — the seat not taken, the ride held, the seat not left — and is read like any failed verb.
- **A body declared `outrun` is walked beside, not removed.** Every step the path walks while it is loose is a row of the `pursuit` stage: the bot does the step with nothing staged away or healed, reads the body once a second, and the row is red on the body gone (`pursuer_lost`) or no reading (`unread`). A death there is a measurement: the bot respawns, walks the step again from the respawn, and the run counts it; only a death loop — more deaths on one step than its proven route has waypoints — fails the step. The run closes with `[pursuit] n pursued step(s) of N, …; closest approach d; x death(s)`: the deaths are the designer's number to read, not a red. A red `pursuit` row or a death loop is the delve's, read like any other: move the body, the lane or the beat, never the proof.
- **The ladder does not fight, and says nothing about whether a fight can be won.** `staged_removals` lists every body the HARNESS took out of the delve and why; it is the harness acting, not your delve behaving. Whether the delve is too hard is the owner's hour.
- Reading one death case: `respawn_pos` is where the bot actually came back and `at_checkpoint` is derived from it; `returned` is the walk back from exactly there. `re_engaged` and `outcome` are observed ONLY when `returned` — a case that never got back reads `outcome: unproven`, which means the loop was never in a position to be judged, not that the fight vanished. `kit_kept: false` is a broken world seal, not a difficulty knob. A red `die-retry` is a content bug of the most serious kind: the delve is completable but dying is not safe. Never set `DELVEWRIGHT_DIE_RETRY=0` to get green — the report records a skipped stage as skipped, not as passed.

## Branch runs

**Branch runs, required whenever the build emitted `validation/branch-plan.json`.** One critical-path run proves one storyline; a campaign that forks must have every branch walked, each in its own fresh world.

```sh
DELVE_OUTPUT="$DELVE_OUTPUT" EULA=TRUE "$DELVEWRIGHT_ENGINE/validation/branch-runs.sh" --project dw-<campaign>-r1
```

Every objective with a `limit` is a world of its own (the run in which that one task lapses), and its path waits the lapse out: the bot walks to where it stands, does nothing, and passes on the expiry. That wait is real game time — the step's `wait_ticks`, at most the whole window — and the build's `limit binding` line states the sum over every expiry world before the run pays it.

It writes `$DELVEWRIGHT_ENGINE/validation/run-out/<id>/branch-runs.json`: per branch, ran or skipped-with-reason, the result, and the build each run walked. A run that walked its branch and still exited non-zero (a run-level check, such as the sculk ear, failed it) is never a passed row. A world whose server stood still while the host was swapping is a HOST-OVERLOADED row, named UNPROVEN with the host's numbers: nothing about its path was judged, so run it again once the host has room. `DELVEWRIGHT_BRANCHES=<ids>` narrows it for local iteration, and **a narrowed run is not a validated campaign** — the report says which branches it skipped, and the staging gate (`--branch-runs`) refuses a build until every planned world has passed on it.

## On a red

**On any red, triage before touching anything.**

- *Content bug* — your documents declare something wrong, unreachable or unlit: fix the campaign in the documents.
- *Toolchain bug* — the compiler or harness misbehaves on a campaign the diagnostics accept: **stop content work and report it**, with evidence. Never hand-edit compiler output, never restructure the campaign to dodge the bug, never weaken a check or reroll a seed to get green. A workaround that turns a toolchain bug green ships the bug to every future campaign. Escalating is success.

*Reference: when something goes red* maps the symptoms you are most likely to meet to their actual causes.
