# Release notes

The notes of the release being prepared: what the next release of `delvec`, `delvewright-dsl` or the `delvewright` plugin changes for the people who use it. One entry per line the release names, headed by the release's title (`## delvec 1.15.0`); the release workflow publishes the entry as that Release's notes, below the opening it reads from the tree, with a link to everything merged since the previous release of the same line. Every change ever merged is in that link; an entry holds the ones worth telling.

Each of the three lines is released on its own clock — a plugin release needs no engine release — so the pull request that prepares a line's release writes that line's entry from the changes merged since the line's previous release, and drops the entries of releases already published. The published GitHub Release keeps each version's text; nothing accumulates here, and a release whose version has no entry here is refused.

An entry is a summary, and `tools/ci/check-release-notes.py` holds it to that: a short `### Highlights` section, then the changes as bullets under at least one `### <group>` — the Keep a Changelog kinds (`Added`, `Changed`, `Deprecated`, `Removed`, `Fixed`, `Security`) or the areas of the engine they touch — within the ceilings `tools/lib/release_notes.py` states, every line written for the reader: a line that is a merged change's own title is refused, and so is an entry for a version the tree has moved past. A closing paragraph may say what the entry leaves out.

## delvec 1.21.1

### Highlights

- A large map opens on a slow host. The world is built in small steps, so the server answers its players the whole time: one town whose longest step held an idle 32-core server for 6 seconds now holds it for under one, and one core is enough to build it.

### Fixed

- The server no longer halts itself while a large map is being built for the first time. A step of the build writes at most 10,240 blocks, or places one piece, and holds at most 16 new chunks, whatever the size of the map. A fast host therefore takes longer over the first build of a large map — about three minutes for the largest town — and answers its players throughout.
- A player who joins while the world is still being built stays connected and unharmed, and is taken to the entry when it stands. A server nobody has joined builds the whole world before it pauses.
- A server stopped in the middle of the first build goes on from the step it had reached.

### Changed

- A piece that holds up another piece's sand or gravel is placed before it, unless one of the two writes over the other.
- A player who joins before the world stands waits as a spectator over the entry and is told that it is still being built; the class is chosen once it stands.

The world a campaign builds is the same, block for block. Build the campaign again to have it; a delve already built keeps the load it was built with.

## delvewright-dsl 0.96.0

### Highlights

- The format can say that an act is confirmed by everybody present before it takes hold.

### Added

- `confirms` in the quests document, and `confirm` on a dialogue option, a shop offer, a trigger and an `interact`, `reach-anchor` or `when` objective: the act asks first, and happens when nobody present is left who has not said yes.
- `respawn_wait.when`: the part of the story in which a fallen player waits.

## delvewright 1.21.1

### Highlights

- The page pins `delvec` 1.21.1.

### Fixed

- A delve made through the page opens on a slow host, however large its map.
