# Release notes

The notes of the release being prepared: what the next release of `delvec`, `delvewright-dsl` or the `delvewright` plugin changes for the people who use it. One entry per line the release names, headed by the release's title (`## delvec 1.15.0`); the release workflow publishes the entry as that Release's notes, below the opening it reads from the tree, with a link to everything merged since the previous release of the same line. Every change ever merged is in that link; an entry holds the ones worth telling.

Each of the three lines is released on its own clock — a plugin release needs no engine release — so the pull request that prepares a line's release writes that line's entry from the changes merged since the line's previous release, and drops the entries of releases already published. The published GitHub Release keeps each version's text; nothing accumulates here, and a release whose version has no entry here is refused.

An entry is a summary, and `tools/ci/check-release-notes.py` holds it to that: a short `### Highlights` section, then the changes as bullets under at least one `### <group>` — the Keep a Changelog kinds (`Added`, `Changed`, `Deprecated`, `Removed`, `Fixed`, `Security`) or the areas of the engine they touch — within the ceilings `tools/lib/release_notes.py` states, every line written for the reader: a line that is a merged change's own title is refused, and so is an entry for a version the tree has moved past. A closing paragraph may say what the entry leaves out.

## delvec 1.17.0

### Highlights

- `delvec` speaks the format `delvewright-dsl` releases beside it: tasks with a time limit, rides on boats, minecarts and mounts, races, map modes, a journal that keeps what was done, staged moves of a body, and stated clues.
- The bot plays the critical path as a party: every member present is carried across a crossing or a teleport, and a completion runs once whatever the party's size.
- A ridden leg is proven and walked end to end, and an act done from a seat is proven from the rider's eye.
- An unwalled side of a ground place meets the land in steps at the place's declared grade.
- Every picture drawn while working is a quick frame in seconds; `--hq` path traces only the pictures a storybook ships.

### Added

- A limited task's clock, countdown and two settlements are emitted; each limited task is a story world of its own, which the bot walks by waiting the lapse out, and the build states the wait before the run pays it.
- Vehicles are seated, re-seated and ridden: the route proof walks a ridden leg in the vehicle's medium, the bot reports every ride in `rides[]`, and generated PackTest templates seat and drive each vehicle.
- A race's course is proven checkpoint by checkpoint; a `reach-anchor` that runs a course must have its anchor inside the finish (`DW1144`), and the bot waits for the race's end from the exported path.
- A map mode is held in every guard: a held quest's clocks stand still, and the path walks the mode's held quests outside it.
- The journal keeps every line a task's play wrote; a `record-outcome` line no story world can show is refused (`DW1104`), a loss no story world dates is refused (`DW1112`), and `delvec analyze` prints the reviewer's table of what the journal keeps.
- A staged hop whose arc passes through a solid block is refused (`DW1103`), and every declared hop has a witness on a running server.
- A stated clue must name something that can present it (`DW1136`), and on the main line it must be presented before its step (`DW1137`).
- An `interact` over an area is clicked by the bot from the stance the engine proves, and one nobody can use as declared is refused (`DW1143`).
- A raised item the pinned game never holds in use is refused (`DW1092`), from a table read out of the jar.
- A body's vanilla variant is checked against an entity-variant table read from the jar and measured on the server.
- The route swims a connected body of water at the measured swim rate, and the water ledger states each leg's breath debt.
- A census counts the bodies in a box, and a trigger fires when a body enters, a target is shot, an item is raised, or a blow or a touch lands on an actor.
- A datum kept for the whole party shows on the sidebar as one line for everyone.
- The grade's ledger is written to `validation/grade.json`, and the place handout states where each side meets the ground and where it drops.

### Changed

- `delvec cameras` and `delvec panorama` draw quick frames by default; `--hq` path traces the delivered pictures, `panorama --spp` requires `--hq`, and `cameras --preview` is gone. A path-traced run first prints how many frames it will trace and the samples it will spend.
- A showcase picture draws every chunk its own scene loads, however far that is past the server's view distance.
- The branch-run worlds run side by side, each as its own project on one image; a world whose server stood still on a swapping host is reported as unproven, not failed.
- The bot run's wall-clock budget is derived from the build it walks and printed at the start; `DELVEWRIGHT_RUN_TIMEOUT_MS` is an override, printed as one.
- A fight's reach is the follow range the emitted mob has, read from the pinned jar, and the reach graph's ceiling is the world's own size.
- A build declares the command quota its own sources need, measured at a full party; a fork whose selector no count bounds is refused.
- Every block of the pinned game but the command and structure blocks may be used in a piece: the building-palette allowlist and `delvec prefab audit --allowlist` are gone, and an id the pinned game lacks is an error (`DW0733`).
- The staging gate stages a campaign that took no reference pictures, its design record a stated zero.

### Fixed

- A cutscene puts each player back where they stood.
- A shop offer whose gate is closed is not drawn.
- A boat is placed afloat in its water, where the server rests it.
- The route proof no longer stands or lands a body on a big dripleaf, which tips under it.
- A story world's path performs what it reads — the choice, the trigger the choice opens, the purchase — and keeps out of every trigger it leaves unfired.
- The die-retry stage no longer scripts a death where the fight's own bodies may fire a story trigger the walked world never performs.

The entry leaves out documentation, tests and release machinery, which change nothing in what a creator does.

## delvewright 1.17.0

### Highlights

- The page pins `delvec` 1.17.0 and describes every surface the format gains with it.
- Work in quick frames: the page draws `--hq` only for the storybook's pictures.

### Added

- The quest pages describe time-limited tasks, failing a task, recording how a task went, vehicles and rides, races, map modes, a body's variant, staged moves, an `interact` over an area, a gathered `collect` and stated clues.
- The ladder page explains the `rides[]` record and the wait a limited task's story world costs.

### Changed

- Every look at a camera or the panorama while working is a quick frame; `--hq` is drawn once, for the storybook.
- A campaign that took no reference pictures carries no design record, and the staging gate states the zero.
- The bot run's time budget comes from the build; the page no longer asks for a timeout.
- The page is proven against `delvec` 1.17.0.

### Fixed

- The starter's place survey treats an unwalled side of scenery as out of walk, and claims no way out through it.
- A stair flight lays one row per course, and a flight through a hole in a lid stands its last treads in the hole.

The entry leaves out the release machinery itself, which changes nothing in what a creator does.

## delvewright-dsl 0.90.0

### Highlights

- An item stack can carry the game's own components beyond the ones the format names: its look, its sound, its swing and its tooltip.

### Added

- Every item stack — a class kit entry, a `loot` fill, a `give-item`, a worn piece, a drop — takes `components`: a component id of the pinned game mapped to its value in the game's own JSON form, `!<id>` removing one the item has by default. Only a component that changes how a stack looks, sounds, reads or strikes is admitted; a component whose fact one of the stack's own fields already holds is refused, and names that field.
