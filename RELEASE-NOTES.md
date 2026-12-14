# Release notes

The notes of the release being prepared: what the next release of `delvec`, `delvewright-dsl` or the `delvewright` plugin changes for the people who use it. One entry per line the release names, headed by the release's title (`## delvec 1.15.0`); the release workflow publishes the entry as that Release's notes, below the opening it reads from the tree, with a link to everything merged since the previous release of the same line. Every change ever merged is in that link; an entry holds the ones worth telling.

Each of the three lines is released on its own clock — a plugin release needs no engine release — so the pull request that prepares a line's release writes that line's entry from the changes merged since the line's previous release, and drops the entries of releases already published. The published GitHub Release keeps each version's text; nothing accumulates here, and a release whose version has no entry here is refused.

An entry is a summary, and `tools/ci/check-release-notes.py` holds it to that: a short `### Highlights` section, then the changes as bullets under at least one `### <group>` — the Keep a Changelog kinds (`Added`, `Changed`, `Deprecated`, `Removed`, `Fixed`, `Security`) or the areas of the engine they touch — within the ceilings `tools/lib/release_notes.py` states, every line written for the reader: a line that is a merged change's own title is refused, and so is an entry for a version the tree has moved past. A closing paragraph may say what the entry leaves out.


## delvec 1.19.2

### Highlights

- A campaign's generated PackTest no longer slows or fails depending on which tests ran before it: its template runs alone on an empty server, and each drive clears the waves, items and orbs the previous one left.

### Fixed

- A test that takes every body now runs with only its own dummy online: its first commands dismiss every other player, so a dummy an earlier test left standing or dead at a gathering point is no longer handed the party's gives, whose dropped stacks piled up as thousands of items and stalled the run.
- The campaign template opens each drive on a fresh world: every declared wave's bodies and mounts are killed, its countdown and resting mark are reset, and every item and experience orb is removed, so the waves a previous phase seated no longer crowd the next one or kill the template's own dummy.
- A line that kills every entity of a world-wide selector now makes its template run alone, because it would kill what a sibling spawned.

The entry leaves out documentation, tests and release machinery, which change nothing in what a creator does.

## delvewright 1.19.2

### Highlights

- The page pins `delvec` 1.19.2.

### Changed

- The page is proven against `delvec` 1.19.2.

The entry leaves out the release machinery itself, which changes nothing in what a creator does.
