# Release notes

The notes of the release being prepared: what the next release of `delvec`, `delvewright-dsl` or the `delvewright` plugin changes for the people who use it. One entry per line the release names, headed by the release's title (`## delvec 1.15.0`); the release workflow publishes the entry as that Release's notes, below the opening it reads from the tree, with a link to everything merged since the previous release of the same line. Every change ever merged is in that link; an entry holds the ones worth telling.

Each of the three lines is released on its own clock — a plugin release needs no engine release — so the pull request that prepares a line's release writes that line's entry from the changes merged since the line's previous release, and drops the entries of releases already published. The published GitHub Release keeps each version's text; nothing accumulates here, and a release whose version has no entry here is refused.

An entry is a summary, and `tools/ci/check-release-notes.py` holds it to that: a short `### Highlights` section, then the changes as bullets under at least one `### <group>` — the Keep a Changelog kinds (`Added`, `Changed`, `Deprecated`, `Removed`, `Fixed`, `Security`) or the areas of the engine they touch — within the ceilings `tools/lib/release_notes.py` states, every line written for the reader: a line that is a merged change's own title is refused, and so is an entry for a version the tree has moved past. A closing paragraph may say what the entry leaves out.


## delvec 1.19.0

### Highlights

- A build spends what its edit moved. On the festival town a cold build takes about 14 minutes where it took about 39, a build that changes nothing about 2 minutes where it took about 12, and one changed line of dialogue about 4 minutes where it took about 16; the peak memory of a cold build falls from about 11 GB to about 8 GB. The measurements are one host's, in `delvec`'s own spec; no byte of a build tree moves.
- Every build ends with a `cost:` line saying where the time went (derivations, emission, checks, fingerprints) and the peak memory, and writes the same figures to `<campaign>/.out/build-cost.json`.
- A world-edits batch applied at build is judged by what it wrote; the world the last of them leaves is judged by the build's checks of the final world, and a refusal names the first batch whose world it comes from.

### Added

- The `cost:` line, printed last by `delvec build`, and `<campaign>/.out/build-cost.json`, one row a phase of the build with its wall and CPU seconds.
- The `groups:` line of a proven build, counting the checks run side by side; the `review worlds:` line, counting the story-state worlds written, how many differ and how many were encoded; and clauses on the `proofs:` line for the small derivations kept, the edit batches laid and the worlds judged.
- `tools/maintenance/phase-table.py` folds a build's stamped log (`DELVEC_PHASE_TIMING`) into a table of phases, checks and kept derivations.

### Changed

- A world's identity is taken a section at a time, so an edit to one block or one line of dialogue moves only the checks that read what it changed. A small derivation the build itself consumes, the frames closure included, is kept in the proof store, and `--look` reads and keeps those.
- Checks that are handed the same facts run side by side under one thread budget, `DELVEC_THREADS`, shared by every map of work in flight; the build gives freed memory back to the system after each check on Linux.
- A story state's world is encoded as its difference from the load world, and the shut ways' eyes are walked in chunks, with the same answers.
- The document checks of `delvec build` are kept in the proof store as the world checks are; `delvec validate` and `analyze` run them with none.
- `delvec edit` and the build judge a batch of the edit script alike: a world-edits batch applied at build is no longer judged in the world between it and the next batch, so a script whose batch breaks an invariant that a later batch restores now builds.

### Fixed

- The dialogue-mask PackTest drive clears every settlement score a node's guard reads and breaks each on its own, so a leftover settlement of another test no longer decides the mask and red a delve that has no defect.

The entry leaves out documentation, tests and release machinery, which change nothing in what a creator does.

## delvewright 1.19.0

### Highlights

- The page pins `delvec` 1.19.0 and teaches the build's `cost:` line.

### Changed

- The build step says what the `cost:` line states and where `.out/build-cost.json` is written, so a slow build is read before it is blamed.
- `delvec edit` is described as the engine judges it: each batch by what it wrote and an effect-applied batch's world whole.
- The page is proven against `delvec` 1.19.0.

The entry leaves out the release machinery itself, which changes nothing in what a creator does.
