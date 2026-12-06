# Release notes

The notes of the release being prepared: what the next release of `delvec`, `delvewright-dsl` or the `delvewright` plugin changes for the people who use it. One entry per line the release names, headed by the release's title (`## delvec 1.15.0`); the release workflow publishes the entry as that Release's notes, below the opening it reads from the tree, with a link to everything merged since the previous release of the same line. Every change ever merged is in that link; an entry holds the ones worth telling.

Each of the three lines is released on its own clock — a plugin release needs no engine release — so the pull request that prepares a line's release writes that line's entry from the changes merged since the line's previous release, and drops the entries of releases already published. The published GitHub Release keeps each version's text; nothing accumulates here, and a release whose version has no entry here is refused.

An entry is a summary, and `tools/ci/check-release-notes.py` holds it to that: a short `### Highlights` section, then the changes as bullets under at least one `### <group>` — the Keep a Changelog kinds (`Added`, `Changed`, `Deprecated`, `Removed`, `Fixed`, `Security`) or the areas of the engine they touch — within the ceilings `tools/lib/release_notes.py` states, every line written for the reader: a line that is a merged change's own title is refused, and so is an entry for a version the tree has moved past. A closing paragraph may say what the entry leaves out.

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

## delvewright-dsl 0.94.0

### Highlights

- An item stack can carry the game's own components beyond the ones the format names: its look, its sound, its swing and its tooltip.
- A campaign can declare a condition, a test written in the game's own `execute` clauses, and gate anything on it.

### Added

- Every item stack — a class kit entry, a `loot` fill, a `give-item`, a worn piece, a drop — takes `components`: a component id of the pinned game mapped to its value in the game's own JSON form, `!<id>` removing one the item has by default. Only a component that changes how a stack looks, sounds, reads or strikes is admitted; a component whose fact one of the stack's own fields already holds is refused, and names that field.
- `conditions[]` in the quests document: each a `party` or `player` test of one or more clauses, and `requires_conditions` on every gate. A condition over flags and data is proven like the gate's own terms; any other is honoured in play and never relied on to finish the story.
- `intents` in the world document: the craft properties a campaign wants held, such as `play-in-light` and `tasks-findable`. A check of a declared intent refuses what it finds; a check of an undeclared one is a row of the build's craft report, and the build goes on.
