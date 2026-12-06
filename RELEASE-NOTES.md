# Release notes

The notes of the release being prepared: what the next release of `delvec`, `delvewright-dsl` or the `delvewright` plugin changes for the people who use it. One entry per line the release names, headed by the release's title (`## delvec 1.15.0`); the release workflow publishes the entry as that Release's notes, below the opening it reads from the tree, with a link to everything merged since the previous release of the same line. Every change ever merged is in that link; an entry holds the ones worth telling.

Each of the three lines is released on its own clock — a plugin release needs no engine release — so the pull request that prepares a line's release writes that line's entry from the changes merged since the line's previous release, and drops the entries of releases already published. The published GitHub Release keeps each version's text; nothing accumulates here, and a release whose version has no entry here is refused.

An entry is a summary, and `tools/ci/check-release-notes.py` holds it to that: a short `### Highlights` section, then the changes as bullets under at least one `### <group>` — the Keep a Changelog kinds (`Added`, `Changed`, `Deprecated`, `Removed`, `Fixed`, `Security`) or the areas of the engine they touch — within the ceilings `tools/lib/release_notes.py` states, every line written for the reader: a line that is a merged change's own title is refused, and so is an entry for a version the tree has moved past. A closing paragraph may say what the entry leaves out.


## delvec 1.18.0

### Highlights

- A campaign carries its own content: functions, advancements, predicates, enchantments and tags under `content/`, written as the game writes them. The build judges every line it ships against the pinned command tree and refuses only what is broken, acts on the server, or writes something a proof rests on without the engine being able to read or bound it.
- A condition, a test in the game's own `execute` clauses, is how that content reaches the story: every gate, a `when` objective and a `when` trigger read it.
- A play states, in a player's inputs, what the campaign's own content does. The build proves the party can make every input, `delvec trial` runs the play on the pinned server, and the bot performs it on the delve as it ships.
- Every diagnostic code has a kind, and the kind alone decides whether it refuses. A finding no document declared an intent for is a row of `validation/craft-report.json`, and the build goes on.
- A build runs again only the checks whose inputs moved since the last one. `--cold` runs every check, for the build that ships; `--look` builds a map to walk with no check at all.

### Added

- `delvec names <campaign>` lists every name a content file may use — a place, a box, a body, a flag's, a datum's or a condition's score, the members a lethal volume has caught — so no coordinate is ever typed; a name that resolves nowhere is `DW1146`.
- The `run` effect calls one of the campaign's functions from any effect bundle: once, as each player, or as each body of an actor or a wave.
- Every item stack takes `components`, the game's own item components in its own JSON form; a component whose fact a field of the stack already holds is refused (`DW1152`).
- `conditions[]` and `requires_conditions` on every gate; a condition the engine can derive is proven like any flag, and any other is honoured in play and never leaned on to finish the story (`DW1153`–`DW1158`).
- `plays[]`: what a player does, step by step (`go`, `look`, `hold`, `use-item`, `use-block`, `use-body`, `strike-body`, `mount`, `dismount`, `sneak`, `jump`, `drop`, `wait`), and the condition that then holds. A `when` the story needs that rests on a script is owed a play (`DW1159`–`DW1163`).
- `delvec trial <campaign> --build <out>` runs each due play on the pinned server with one test body and keeps its verdict in `.out/trial-ledger.json`; `--all` tries every play again, `--status` runs nothing, `--jobs` runs trials side by side.
- An authored command may write blocks, bodies, holdings or harm: the engine reads the write where its target and value are literal and its firing certain, a declared frame bounds it where they are not, and every claim — reach, safety, holdings, harm — is proven again on the world the content leaves (`DW1171`–`DW1176`).
- `world.intents` declares the properties a campaign wants held; a report under a declared intent refuses. The build prints one line per declared intent with the objects its checks judged, and a `checks:` line counting the reports by intent.
- The proof store under `<campaign>/.out/proofs/`, the proof ledger beside it, and a `proofs:` line saying how many checks ran and how many were kept.
- `delvec codes` prints each code's kind, with its claim or its intent, and the census by kind on stderr.
- `--json` diagnostics carry `kind`, the claim or intent, and `outcome`.

### Changed

- A trap's dispenser is fired by a command, and nothing joins it to its trigger; a signal source in reach of a block that reads a signal is refused, in a piece and in every world the build writes (`DW1047`, `DW1165`–`DW1167`).
- The bot makes every input the way a player's client does — walk to the stance, turn, hold, send — on the server the delve ships with, and its run report states each play and each engine verb it performed.
- Every press, collect and trigger stance is proved by one click question, the same one the bot's click asks: a press no stance of the walk makes is refused at the build (`DW0426`), not at export.
- Forty-three checks that refused a property no document declared now report instead, each under the intent whose declaration makes it refuse again; the catalog states each code's kind.
- A timed hazard the player cannot watch before committing to it is refused in every campaign, with or without a bonfire (`DW0388`), and `delvec schem convert` refuses a schematic carrying a forbidden block or entity (`DW0700`), writing nothing.
- `delvec analyze` and `delvec build` stop on a refusal of the analysis, never on a finding that only reports.
- The staging gate refuses a look tree first, carries the craft report's counts into its token, and with `--cold` refuses a build whose proof ledger shows a kept check or a premise tried on another build.
- A delve image refuses to build from a look tree.

### Removed

- The `body-enters` trigger: a `when` trigger on a condition over a census does the same.
- The error and warning severities as something a raising site chooses: a diagnostic's severity is its code's kind's.

### Fixed

- A path performs the act that produces every flag it reads, a purchase, a disarm or a trap's payload included, instead of being credited with it.
- A story world's chronicle dates the choices its path takes in front of a step.

The entry leaves out documentation, tests and release machinery, which change nothing in what a creator does.

## delvewright 1.18.0

### Highlights

- The page pins `delvec` 1.18.0 and teaches the campaign's own content: what no field holds is written as the game's own files, in the round it is needed.
- A report is read and never stops a step; the build that ships is built `--cold` and gated `--cold`.

### Added

- The content step: run `delvec names` before writing a content file, call functions with `run`, reach the story through conditions, and state a play for every task that rests on a script.
- The ladder runs each play's trial first, and reads the run report's `plays` and `verbs` blocks.
- When something goes red: a red or unjudged trial, a play the bot failed, rows in the craft report, a look refused by the staging gate, and the gate's `cold:` refusals, each with its repair.
- A new campaign's `world.json` declares the two intents a player would be stuck or lost without: `play-in-light` and `tasks-findable`.

### Changed

- A thing the documents have no field for is content, never a capability gap; a gap is only what the engine refuses or does not prove.
- A `when` trigger on a condition replaces `body-enters` on every page that used it, and a trap's dispenser is described as the engine fires it.
- `--stage-anyway` serves a look build, labelled unproven, and a look is never handed over.
- The page is proven against `delvec` 1.18.0.

The entry leaves out the release machinery itself, which changes nothing in what a creator does.

## delvewright-dsl 0.94.0

### Highlights

- A campaign can carry its own content under `content/`, and the format names it: the `run` effect, `components` on every item stack, frames that bound what a function writes.
- Conditions, plays and intents: a test in the game's own clauses that any gate reads, a statement in a player's inputs of what content does, and the craft properties a campaign wants held.

### Added

- `delvec schema --stage content` describes the kinds of file `content/` may hold and the names they may use.
- Every item stack — a class kit entry, a `loot` fill, a `give-item`, a worn piece, a drop — takes `components`: a component id of the pinned game mapped to its value in the game's own JSON form, `!<id>` removing one the item has by default. Only a component that changes how a stack looks, sounds, reads or strikes is admitted.
- The `run` effect, with an optional `audience` of the party or of an actor's or a wave's bodies.
- `conditions[]` in the quests document, each a `party` or `player` test of one or more clauses, and `requires_conditions` on every gate; a `when` objective and a `when` trigger.
- `plays[]`: an optional `given` gate, `steps[]` in a player's inputs, `then` a condition, and `within` ticks.
- `frames[]`: for one content function, the places its computed writes may reach and the blocks it may lay; `dealt_by` on a lethal volume a content function deals.
- `intents` in the world document: the craft properties a campaign wants held, such as `play-in-light` and `tasks-findable`. A check of a declared intent refuses what it finds; a check of an undeclared one is a row of the build's craft report.
- Every diagnostic carries its code's kind (`validity`, `danger`, `engine`, `protection`, `claim` or `report`), and the kind alone decides whether it refuses.

### Removed

- The `body-enters` trigger.

The entry leaves out the Rust API's internal moves, which change no document.
