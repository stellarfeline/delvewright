
# Reference: when something goes red

The symptoms most likely to stop you, and what they actually mean.

## Contents

- [Validate and build](#validate-and-build)
- [Run and stage](#run-and-stage)
- [Toolchain reds](#toolchain-reds)

## Validate and build

**`DW0874`: "this campaign directory is missing N of the 6 stage documents" (exit 1).** Not a fault — `delvec validate` is whole-campaign and needs all six required documents on disk. The refusal names every one that is absent, the whole set of six, and what a stub is; stub the ones you have not written yet. Step 1 has the names and the one document whose stub is not empty.

**`internal error: cannot read campaign dir: …` (exit 10) instead.** That is a different finding and it is not an authoring state: either the path is not a campaign directory at all, or a document is there and cannot be opened. Check the path first.

**Step 3 ends red and nothing you do clears it.** Expected — read *Where step 3 ends*, which gives the rule: a refusal whose message names something only `quests.json` or `dialogue.json` can supply is the state of a campaign whose plan is written and whose quests are not, and it clears at step 5. It is a list of codes, not two, and the list is longer than it looks — `DW0172`, `DW0482` and `DW0197` are the same absence seen from the branch, the fork and the cast. Writing empty stage-5 quests to get past them makes it worse, and `DW0150` says so.

**`DW0991`: "the only route … climbs a climbable the world does not keep".** A ladder or vine on the route has nothing to hang on — usually a ladder facing INTO its wall. The message names each rung and the face it lacks. Turn the ladder to face away from the wall (`facing` is the way a body climbing it has its back), or give it a sturdy block behind; never move the objective.

**"shut gate(s) do not separate their two sides".** A body gets round a shut gate — a gated connection's bar, a gate station, a prefab gate — by walking, falling, jumping or swimming, and reaches the far side before the story opens it. The message names the gate, the quest step it is shut at, the cell the way round starts from and ends at, its moves by kind, where it leaves the walked ground and where it is back on it, and the gates it passes (a clocked door counts as open). Close the way round in blocks: wall the water off where the body goes in (down to the bed, not a course over the surface — a body does not dive, but it swims across the top), raise the edge it climbs, jumps or drops over, or close the second way the plan left open. Never fence walkable-looking ground with an invisible barrier or mark it unwalkable, and never move the gate's objective to dodge it. If the party is meant to get round the gate — the door closes a loop — declare the connection `shortcut`, or, where only one side may open it, name that side in its `gating.opens_from`.

**A gated connection's seam "is a front".** A `gating` builds a way shut with a bar in its opening, and a `contact` has no opening. Give the seam a standard `opening`, or remove the `gating`.

**A gated connection "nothing in this campaign opens".** Nothing names its `anchor/seam-<edge>`. Write the `open-gate` at the beat whose completion the gating names (or a `shortcut`, or a `timed-gate`), or remove the `gating`.

**`DW1002`: a block "the server drops", "not kept where it is written", or "not kept in some configuration the story can reach".** The server will remove a block the build writes: it pops off as an item, or falls. The message names the block, its cell, the write (function and line of the shipped datapack, and the command) or the piece holding it, and what its neighbour must give. Repair it where the block is authored, never by moving the write later:

- *falls* — gravel, sand or concrete powder over air when its write has run. Give it a block under it **in the same piece or edit that writes it**; ground written by a later step is not under it yet. The street surface of a piece carries its own bed.
- *needs the block … to give …* — a torch, lantern, lever, button, flower or carpet with nothing to hang or stand on. Hang it on a block no write removes, or state the face it is on (`stone_button[face=floor]` stands on the block under it; the bare `stone_button` hangs on the wall north of it).
- *may hold … left by …* — a runtime write (a gate, `clear-region`, a collapse, a trap's or a branch's `set-block`) can leave its support missing. Move the block off that cell's neighbour, or have the write itself lay what holds it.

The build stops before a server boots; `check-written-world.py`'s item-entity count is the server's own answer if one is booted.

**"The party walks up to its back" (build, exit 3).** A body the party talks to faces away from the way the route delivers them, and its watch does not turn it to them — a class watch turns only to that class, and a short `within` may not reach the approach. Its home anchor's `facing`, or the turn a walk left it on, is more than 90° off the party's approach. Declare the `watch` the message prints on that npc, so it turns to the party as they arrive; or stand it where the party comes at it from the front. Never move the objective or reroll to change the approach.

**"… of the N cell(s) a player can talk to it from lie behind it" (build, exit 3).** An NPC that declares `"watch": "none"` is judged from every side a player can talk to it from, not only the route's. When one facing faces every one of those cells the message names it: declare the anchor's facing that way. When none does, the body stands in the open: give it an `offset` (and its cast entry the same mark) that puts a wall or a counter at its back. If the scene does not really need the body to stay still, remove `"watch": "none"` and it watches the party.

**"The party can see one person twice" (validate, exit 1).** Two declarations carry one name and some story state has both in the world — usually a character re-declared per scene and spawned without the previous body leaving. Despawn the leaving body in the same effect list that spawns the next one (one list is one tick, so the swap is never seen); a despawn in a later `sequence` step or `on_arrive` leaves both standing meanwhile. If they really are different people, give each its own `name`.

**`DW0891` says to seat the volume "on an anchor at the pit's bottom" and the place is detailed.** A quest names only the node's owed names, so declare a station on the node (`kind: point`), bind it in `detail-plan.json` to the piece's anchor on the pit's floor, and put the volume's `region.anchor` on it. That anchor may stand in the piece's `no_body` region. `DW0845` refuses it only when something else (an NPC, an objective, a wave) names the same station, and it names that use: give the volume a station of its own.

**`DW0438`: a `collect` "adopts a holder that is not there" — the anchor "holds `minecraft:air`, not a holder".** The anchor the collect's `holder` names is not standing on a container, an item frame or an armour stand — an anchor named `anchor/chest` is not evidence there is one. The message lists every anchor in the assembled world whose cell holds a container nothing else fills: point `holder` at one of those. When it lists none, the holder is furniture a piece must carry — detail the place with a piece that places one. Dropping `holder` is not the fix: the compiler then conjures its own chest beside the anchor. Read *Reference: what a quest can do* → *Items, containers and loot*.

## Run and stage

**A trial is red or not judged** (`delvec trial`, exit 2 or 3). By symptom:

| Code | Symptom | Repair |
|---|---|---|
| `DW1164` | `delvec validate` refuses a play step: a `use-item` held `for` ticks, or a `jump` in the saddle | grant the step (with its `yields`), have the content answer an input a trial can make, or rest the claim on a condition the engine derives |
| `DW1168` | the outcome or a stated `yields` did not follow; a mount or dismount did not take; a named stack was in no slot; the body died | make the content answer the input the outcome rests on (the row names the step the window followed; an input the game did not take is said beside it, and is not always the cause), restate the steps as a player makes them, raise `within`, or grant what takes skill, luck or a creature's choice |
| `DW1169` | a cell near the play changed that no input sets | move what the play does away from the world, or make the change the story's own effect |
| `DW1170` | the condition already held before the first step | tighten the condition or the `given` until the play is what makes it true |
| `DW1177` | not judged: the state the build proved was not on the server (a `given` term, an item, the body's mode, a target, a cell moving by itself) | the engine's: report it with the row; do not edit the play to get round it |
| `DW1178` | not judged: the trial did not run as planned (no load, a refused resource, a hang, another instrument, a tree that does not hash to its plan) | rebuild the tree, check Docker and `EULA=TRUE`; a refused resource is your content's, named in the load check |

**A play the bot performed is red** (the run report's `plays` row with `verdict: failed`). Its `finding` names the class, the step as you wrote it, and what was read. By class:

| Class | Symptom | Whose | Do |
|---|---|---|---|
| *given* | a `given` term did not hold in front of the play | the engine's | record it in the final report as an engine limit (debug flag); do not edit the play to get round it |
| *leg* | the body could not walk to the step's stance | the engine's | record it; do not move the play |
| *target* | what the step acts on is not there | the engine's | record it |
| *pick* | the click lands on something else first, named | the engine's | record it; do not move the target |
| *input* | the game did not take the step as written: the hand, the seat, the sneak, the drop | the engine's | record it |
| *yield* | a step's `yields` was not in the body's hands after it | the campaign's | make the content leave the stack, or state the `yields` it leaves |
| *outcome* | every step was made and the `then` did not come true in its window; the steps that ended received or sent are named | the campaign's | make the content answer those inputs; restate the steps as a player makes them; raise `within` |
| *refused* | the server refused a granted step's command, or the step is one the bot does not make (a sneak in the saddle) | the toolchain's, or the play's for a sneak in the saddle | write the `dismount`, or release the sneak before the `mount`; otherwise record it |

A *yield* or *outcome* red on a tried premise means the play held for the trial's test body and not for a client after walking there. A failed engine verb (a `perform` step of a reach, a press, a trigger, a lapse, a `when`, a ride or a gather) is the engine's whatever its class: record it. None of these is a question for the user.

**A bot step times out with "objective … did not complete".** Read the rest of that line before touching the campaign. The bot reports the server's own answer to the `/trigger` it sent: *the server ANSWERED …* means the trigger reached the delve and a datapack guard consumed it — a re-used world whose scoreboard already carries the objective does exactly this, so run `fresh-volumes.sh --project <id>` and re-run before believing the content is at fault. *The server never answered …* means the command never got there and the failure is the harness's, not the delve's.

**`failed to read dockerfile: open Dockerfile.delve`.** The build tree is outside the engine's `validation/`, on the one path that resolves the Dockerfile against the tree: a bare `docker compose` on the `play` or `playtest` profile with no `DELVE_DOCKERFILE` exported. `packtest-run.sh`, `bot-run.sh` and `branch-runs.sh` pass an absolute path and never raise it. Source `.out/env.sh`, which exports `DELVE_OUTPUT` and `DELVE_DOCKERFILE` together — see step 8.

**`refimg: no delvewright.local.toml` (exit 2).** Init I7, path B — and it is the state **every** fresh engine checkout is in, not a file that went missing. The name is gitignored in the engine, so nothing ever shipped one and nobody deleted it: writing it is the step, and it is owed again for every new checkout. The file belongs at `"$DELVEWRIGHT_ENGINE/delvewright.local.toml"`, not here — the tool resolves it against its own checkout and takes no `--config`. It names the file, the section, and where the template is. If the campaign already has an approved `design/` directory you are on path A and do not need this at all.

**A build prints rows in `validation/craft-report.json` and exits 0.** Not a red. A finding under a `report` code is a property no document declared; the build goes on beside it and no step stops for it (*Reference: steps 6-8*, *What the build reports*). Read the rows; repair one in the documents where the design agrees with it. It refuses only under an intent the campaign declares, and then it is a claim the campaign made: repair the document, never the declaration.

**The staging gate refuses "is a look build".** The tree came from a `--look` build, which runs no check. Build it again without `--look` (step 8) and stage that. A look is served only by `playtest-server.sh … --stage-anyway`, labelled unproven.

**The staging gate refuses with `cold:`.** `--cold` is the ship question. *the proof ledger shows N of M check(s) kept* or *is absent* or *is the ledger of another manifest*: the tree was not built with `--cold` after the last change (*Reference: steps 6-8*, *The build that ships*); build it so, then run step 10 on that tree. *its green row was measured on manifest …*: the premise was tried on another build; run `delvec trial <campaign-dir> --build "$DELVE_OUTPUT" --all`. A playtest round's staging does not pass `--cold`.

**The staging gate refuses with a long UNBOUND list.** Not a defect count — see step 13. Read it item by item into the round summary; override deliberately if the session needs a red build.

**`delvec metrics` "prints 223 lines of JSON, not a table".** It prints the table as JSON on stdout and its human summary and binding counts on stderr. Redirect them separately: `delvec metrics > table.json`.

## Toolchain reds

**A red that came from the toolchain rather than the campaign.** Stop content work and report it, with evidence. Never hand-edit compiler output, never restructure the campaign to dodge it, never weaken a check or reroll a seed to get green. Escalating is success.
