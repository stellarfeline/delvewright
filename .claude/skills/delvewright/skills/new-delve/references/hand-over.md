# Step 13 — handing it over

## Contents

- [The storybook](#the-storybook)
- [The engine-version marker](#the-engine-version-marker)
- [The render-distance line](#the-render-distance-line)
- [The host line](#the-host-line)
- [The play server](#the-play-server)
- [The staging gate](#the-staging-gate)
- [The report](#the-report)

## The storybook

**The storybook.** Write `campaigns/<id>/README.md` — the reader-facing introduction. Background and setting ONLY: premise, lore, public NPC introductions (never a persona's `secret`), classes, playtime, the build and play commands. No puzzle solutions, no quest structure, no endings. Images are relative links into `media/`, small JPEGs, exterior or starting-scene shots only, picked from the visual-review set — never interiors or late-game locations. A localized `README.<code>.md` per declared language.

Storybook art is drawn by `delvec` itself, in two passes. Work in quick frames: `delvec --prefabs "$DELVEWRIGHT_PREFABS" cameras <build-dir> --campaign campaigns/<id> -o <dir>` and `delvec --prefabs "$DELVEWRIGHT_PREFABS" panorama <build-dir> -o <dir>` draw quick with no flag, in seconds, for judging *layout*: is the right thing in frame, from the right side, at the right distance; `cameras --draft` is a small, cheap path-traced look at the light. Only when every frame is chosen, draw the shipped images once with `--hq`: `delvec --prefabs "$DELVEWRIGHT_PREFABS" cameras <build-dir> --campaign campaigns/<id> -o <dir> --hq`, plus `delvec --prefabs "$DELVEWRIGHT_PREFABS" panorama <build-dir> -o <dir> --hq` for the whole-map hero shot every release owes (`--bearing` picks the corner). An `--hq` run says before it draws how many frames and how many samples it will spend; minutes a frame is normal there and nowhere else. If the frame you want cannot be stated as a camera, that is a gap to report, not a picture to patch. The whole-map hero's distance and the sky: `$DELVEWRIGHT_ENGINE/docs/reference/showcase-shots.md` §2a–§2b.

## The engine-version marker

**Every edition opens with the engine-version marker**, on its own line directly under the title. This is the one piece of internal machinery a storybook carries — it is what a server host needs before running the delve — so it stays in this exact form and nothing else internal joins it:

```
> **Requires delve engine <max per-stage dsl_version> or newer** — last verified with delvec <version> on Minecraft Java <mc version>.
```

The first number is the MAX `dsl_version` over the campaign's documents; the second is `delvec --version`'s, from the build that just went green; the third is the game version that same line prints, which is the one number a host needs before they can join at all. The check parses the line anchored and whole, so a marker missing the Minecraft clause is reported as MALFORMED rather than as missing, and the expected line is printed back verbatim. The line is byte-identical in every localized edition — it is a version stamp, not prose. A translated gloss may follow on the next line but may not restate the numbers.

**Write no other version number anywhere in the storybook.** The marker is the only one a check can keep true; every other is hand-typed and goes stale in silence. So: no campaign-version stamp, and the host command names `:latest` — that IS the storybook's claim — with one sentence sending a reader who wants an exact version to the release page, where the tag is machine-written.

**That includes the connect line, which is where it bites.** The report's wording names the game version because it is going into a chat message; written into the storybook it is a second version literal and the check refuses it by name. Point at the marker instead — it already carries the number, and it is the one copy anything keeps true:

```
Start the server, then in the Minecraft Java client at the version the marker
above names: Multiplayer → Direct Connect → `localhost:25565`.
```

`localhost:25565` and `-p 25565:25565` are safe to write: the check knows a port from a version.

## The render-distance line

**The render-distance line, when the delve declares a view distance.** A client draws the smaller of its own render-distance setting and the server's, and nothing on the server can raise a client's; the pinned client's default is 12 chunks. So a storybook for a delve whose `world.view_distance` is above 12 carries, directly under the connect line, what the player sets — the number is the build's `server/README.md`'s, copied, never typed from memory:

```
Set your render distance to at least <view_distance> chunks (Options → Video
Settings) — the far views this delve was designed with are not drawn below it.
```

Then prove the engine-version marker — the check reads the marker and every other version literal, not the render-distance line:

```sh
"$DELVEWRIGHT_PYTHON" "$DELVEWRIGHT_ENGINE/tools/creator/check-storybook-version.py" --campaigns campaigns
```

Green before you report. A stale marker waves a host on an old engine straight into a delve their engine cannot run.

## The host line

**The host line, for a server strangers join.** A delve does not clean itself, so a storybook whose reader will leave it running for people they do not know owes them one more line — with its consequence in the same breath, because that half is not guessable:

```
Add `-e DELVE_RESET_WHEN_EMPTY=90` and the world is thrown away and built again
from the image once nobody has been online for 90 seconds, so the next arrival
starts a delve nobody has touched — but then EVERY start resets, and restarting the
container under a party ends that party's run. Leave it out and the world is kept.
The floor is 60 seconds; below it the server refuses to start.
```

## The play server

**The first time the user plays the delve is the finished first version**, so what you hand over is a build that has passed everything a machine can check: step 10's ladder green on it, step 11 where it applies, and your step 12 visual review done. Nothing is handed over before those, and nothing is handed over that they were not run on. Bring the server up once yourself before you report, by either path below: a build that does not reach READY is not handed over, and the staging gate it runs is what the report lists by class.

**One command does all of it** — it builds the campaign, runs the staging gate against that exact tree, starts the container, waits for the datapack to report its world placed (a large map takes minutes; the budget is stated and printed), and verifies over rcon that the datapack actually loaded before it says READY:

```sh
"$DELVEWRIGHT_ENGINE/tools/creator/playtest-server.sh" up campaigns/<id> \
    --prefabs "$DELVEWRIGHT_PREFABS" --delvec "$(command -v delvec)" --out "$DELVE_OUTPUT" \
    --run-report "$DELVEWRIGHT_ENGINE/validation/run-out/dw-<campaign>-r1/run-report.json" \
    --written-world .out/written-world.json \
    --branch-runs "$DELVEWRIGHT_ENGINE/validation/run-out/dw-<campaign>-r1/branch-runs.json"
```

`up` needs `CREATOR_NAME=<the creator's Minecraft name>` in the environment and refuses without it; that name is opped on the served world, everyone else joins as a player. The resource pack is served on port 25580 beside the game port, at this machine's address as other machines reach it (`DELVEWRIGHT_PLAYTEST_HOST` names it when it cannot be found, or when players are across the internet); a player outside the local network needs 25580 forwarded as well as 25565, and joins at that same address instead of `localhost`.

A reference level is served with `--prefabs campaigns/references/<id>/prefabs`.

**`--run-report`, `--written-world` and `--branch-runs` are step 10's records**, and the gate admits only on them: the bot's critical path green, the server's world equal to the engine's model, and — for a build that emitted `validation/branch-plan.json` — every story world the plan names walked to a pass, each for a build with this build's manifest. A build with no branch plan owes no `--branch-runs`. The build this command makes is that build when nothing changed since step 10 — the build is deterministic. A record of another build, a red one, or none is refused, unless `--stage-anyway` overrides it (printed and recorded as an overridden refusal).

**`--stage-anyway` also changes what `up` builds: a look.** The build is a `--look` build, which runs no check, its `manifest.json` carries `look_only`, and the image made from it is kept apart from a proven image of the same campaign. A look is served to be walked and judged by eye, labelled unproven; the gate refuses a look tree first, in one line, and the override prints that as its own `OVERRODE` line. A look is never handed over.

**`--delvec` is optional; this prints it so the command is exact.** Without it the script uses the `delvec` already on `PATH` when that binary IS this engine — its `--version` equal to the engine checkout's `versions.toml` `[engine].version`, which is what Init I3a installed — and otherwise builds from source. Either way it prints, in one line, which binary it chose and why, before it builds anything. Read that line: if it says it is building from source, the `delvec` on `PATH` is a different engine from the checkout at `$ENGINE_REF`, and that disagreement is worth stopping for.

It writes its own build tree wherever `--out` says, so nothing about this path touches the engine's `validation/` directory, and it daemonizes — it prints the connect line and gives you your shell back. `up` also TAKES the host-25565 mutex and holds it until `down`, so no automation can bind the port under the user's feet. Its staging-gate report goes to `<out>.gate/staging-gate.md`, beside the build tree, and it prints that path. The user takes it down with `"$DELVEWRIGHT_ENGINE/tools/creator/playtest-server.sh" down --name <name>`, which also frees the mutex; `--name` defaults to `dw-playtest`.

**Reopening is the same command, and it takes seconds.** The first `up` of a campaign leaves a local image of the admitted build with its world already placed (`delvewright/playtest:<manifest sha256>`); `down` keeps it. Run the same `up` again and, when nothing it was made from has moved — the campaign, the prefabs, `delvec`, `--lang`, the findings ledger — it prints `kept image: … no build, no staging gate, no placement`, checks the image's own admission token against its manifest, and serves it; it prints `joinable <N>s after the command`. Each reopen is a fresh delve: progress from the last session is not kept. Anything that moved builds, gates and places afresh. `status` lists the kept images and their sizes; `down --name <name> --prune` removes them.

**Going back to an earlier point in the story is `restore`.** While a campaign is served, `up` saves a checkpoint of the running world each time a quest completes, named by the title the player was shown (`03 Open the sea gate`); `playtest-server.sh checkpoint "<name>" --name <name>` saves one now, `status` lists them, and `playtest-server.sh restore <number or name> --name <name>` serves that exact world again in about the time of a reopen.

**A large campaign can need more than the heap the build states.** `up` gives the server the ceiling the build computed for its declared view distance (`server/resources.properties` `heap-max`, never below `versions.toml` `[server].heap_max`, printed as `container heap:`) unless you pass `--memory SIZE`; a build with many prefab tiles can still exhaust that (`docker logs` shows `java.lang.OutOfMemoryError` and the readiness probe says so rather than reporting a content defect) — re-run with `--memory 8G` or higher. A build, boot or probe failure past this point removes the container it started and releases the mutex on its own; nothing is left running for you to find later.

The **second path** is the compose pair, for a tree step 8 already left at `"$DELVE_OUTPUT"` — it serves that tree instead of building a fresh one:

```sh
"$DELVEWRIGHT_PYTHON" "$DELVEWRIGHT_ENGINE/tools/creator/staging-gate.py" --campaign campaigns/<id> \
    --build "$DELVE_OUTPUT" \
    --run-report "$DELVEWRIGHT_ENGINE/validation/run-out/dw-<campaign>-r1/run-report.json" \
    --written-world .out/written-world.json \
    --branch-runs "$DELVEWRIGHT_ENGINE/validation/run-out/dw-<campaign>-r1/branch-runs.json" \
    --report .out/round-1-gate.md
EULA=TRUE docker compose -f "$DELVEWRIGHT_ENGINE/validation/compose.yaml" \
    -f "$DELVEWRIGHT_ENGINE/validation/owner-play.yaml" --profile play up
```

**`--report` goes outside `--build`, and the gate refuses it otherwise.** The report names every ledger row, so it prints the strings the ledger's own probes search the build tree for; one written inside the tree is a file the next run counts as evidence about the build. Above it lands in `.out/`, beside the tree rather than inside it.

That form runs in the FOREGROUND and holds the terminal until it is stopped; `docker compose … down -v` is its teardown. Either way the gate runs first — `owner-play.yaml` refuses to start without an admission token minted for that exact build tree, and `playtest-server.sh` calls the gate itself rather than trusting anyone to remember.

## The staging gate

It is not optional and not skippable by going around it: `owner-play.yaml` is the only file that publishes 25565, and it refuses to start the server without a token the gate minted for *that exact build tree*.

**A build with no place detailed is refused outright** — with or without `--strict`, unless `--stage-anyway` overrides it. A campaign is staged only once detailed; step 9 is what makes it so.

**A campaign that took no reference pictures carries no design record, and the gate states the zero.** The pictures are an optional step of the design gate: with no `design.json` and no `design/README.md`, the two design-record rows read `INAPPLICABLE`, counted in their own section and never a refusal; its cameras answer nothing and say in `note` what they frame. A record that is there is held whole: an approved set `design/README.md` names with no `design.json` beside it, a `design.json` with no row, or an approved picture no camera answers is a red. A level built to try something declares `test_level: true` in `world.json` and carries no `design.json` (both at once is refused, `DW1061`); the gate also refuses a source and a build whose `manifest.json` disagree about that declaration.

**A red gate is not a defect count.** It is the list of defect classes a player is not protected from, drawn from every finding ever reported on any campaign — so a campaign that contains none of the objects a row is about shows as `UNBOUND`, and that is a fact about the ledger, not about your delve. Read the list, put it in the report by class, and never backfill a weak check to turn a row green.

**A class this build cannot exercise is not in the red list at all.** A row whose class measured zero across the whole declared design is `INAPPLICABLE`, and is printed in its own section. Those rows still go into the report, by class; they do not refuse the build. A row in the RED list is worth stopping for.

**A build that holds a play is admitted only when every premise is tried.** Each premise is in one of three states, read from the build's trial plan and the campaign's `.out/trial-ledger.json` (pass `--campaign`): **tried** (a green trial at what the build holds now) is admitted; **red** is refused naming the play, the code and the step; **untried** is refused (`premise untried: <play> (premise <hash>) rests on …`), whatever the bot's run says. Run the trials (step 10, *Trials*) before the gate. The gate then joins the bot's `plays` record (the critical path's run report and every world run of `--branch-runs`) to the premises and prints `plays: k performed, f failed of N stated, over R report(s)`: a tried premise the bot failed is refused naming the finding's class and step, and a play no report reached is refused once the reports cover the critical path and every world the plan names. Copy that line into the report. `--stage-anyway` overrides both, printing each premise on its own `OVERRODE` line; a red premise is repaired in the campaign, never by the override. Say in the report which premises were overridden.

To go in anyway on a build the gate refuses, for any reason (red rows, missing proofs, a stand-in):

```sh
"$DELVEWRIGHT_PYTHON" "$DELVEWRIGHT_ENGINE/tools/creator/staging-gate.py" --campaign <dir> --build <out> \
    --stage-anyway "<why this session needs this build now>"
```

`--acknowledge-red <N>` is an optional guard: when given, `<N>` must equal the red count the run above printed.

It prints every refusal it overrode, one line each, records them and the reason, and the server announces it at boot — so anything hit from those classes in that session is the override, not a new finding.

**The craft report goes into the gate's token and refuses nothing.** The gate reads `validation/craft-report.json` and records the count of reports by intent under `proven.craft`, beside `proven.checks` (how many checks the build's proof ledger shows ran and how many kept). Put that count in the report to the user by intent; it is a statement of what the build found that no document declared, and no report stops a hand-over.

**The build that ships is gated with `--cold`.** After the last repair, build `--cold` (step 8), run step 10 on that tree, then run the gate against it with `--cold` added:

```sh
"$DELVEWRIGHT_PYTHON" "$DELVEWRIGHT_ENGINE/tools/creator/staging-gate.py" --campaign campaigns/<id> \
    --build "$DELVE_OUTPUT" --cold \
    --run-report "$DELVEWRIGHT_ENGINE/validation/run-out/dw-<campaign>-r1/run-report.json" \
    --written-world .out/written-world.json \
    --branch-runs "$DELVEWRIGHT_ENGINE/validation/run-out/dw-<campaign>-r1/branch-runs.json" \
    --report .out/ship-gate.md
```

`--cold` refuses a build whose proof ledger (`campaigns/<id>/.out/proof-ledger.json`) shows a kept check, shows no check, or is absent or another manifest's, and a premise whose green trial row was measured on another manifest; each is repaired by running the build or `delvec trial … --all` again, never by editing a record. A playtest round's staging (`playtest-server.sh up`, the compose pair above) does not pass `--cold`.

## The report

**Then report to the user and end your turn** — this hand-over (H) ends the run: the campaign summary, the playtime estimate, the validation results, anything still open, **what the delve asks of its host** — the view distance it serves and the heap the build stated for it (`server/resources.properties` `heap-max`, which the image and the playtest server start with; the hosting side meets it, and a host that cannot runs the image with `-e MEMORY=<size>` knowing what it gives up) — and the two commands they will actually use, below. It also carries:

- **how to get in** — Minecraft Java 1.21.11 → Multiplayer → Direct Connect → `localhost:25565`. That wording is for the message you send them and nowhere else: the storybook's own connect line names no game version;
- **what the machine could not check**, by class: every class the staging gate reported red or could not exercise, and — per item — every finding still open from an earlier round that they must **not** test (see *Playtest rounds*, rule 2). Every `world.textures[]` row is its own item, named as the player sees it (*the red moon*, *the drowned on the shore*), with the sheet `delvec textures` wrote beside it — no machine can confirm a replaced texture; and tell them to **accept the resource-pack prompt** when they join;
- **every departure from the design they will see**, in player words — a forge of campfires where the design drew lava, windows where it drew an open shop front — whether debug is on or off; the engine limit behind one is not named to them;
- **with `DELVEWRIGHT_DEBUG` on, and only then**, a closing section for the engine developer, *Technical decisions and engine limits*: every default the run took, every refusal it met, every limit, workaround and departure, recorded by `debug-note.py` as each happened. Render it from the rows and append it to `GENERATION.md` in the same command, then paste what it printed:

```sh
"$DELVEWRIGHT_PYTHON" "$DELVEWRIGHT_SKILL/scripts/debug-report.py" campaigns/<id> \
    --append campaigns/<id>/GENERATION.md
```

  Off, it prints nothing and appends nothing, so the command is the same either way.

```sh

# play — one command: build, gate, serve, and print the connect line
"$DELVEWRIGHT_ENGINE/tools/creator/playtest-server.sh" up campaigns/<id> \
    --prefabs "$DELVEWRIGHT_PREFABS" --delvec "$(command -v delvec)" --out "$DELVE_OUTPUT" \
    --run-report "$DELVEWRIGHT_ENGINE/validation/run-out/dw-<campaign>-r1/run-report.json" \
    --written-world .out/written-world.json \
    --branch-runs "$DELVEWRIGHT_ENGINE/validation/run-out/dw-<campaign>-r1/branch-runs.json"

# playtest, with in-game notes
EULA=TRUE CREATOR_NAME=<mc name> docker compose -f "$DELVEWRIGHT_ENGINE/validation/compose.yaml" \
    -f "$DELVEWRIGHT_ENGINE/validation/owner-play.yaml" --profile playtest up
```

`owner-play.yaml` is what publishes `localhost:25565`; the base compose file publishes nothing. Both paths run the staging gate first — see *The staging gate* above.

---
