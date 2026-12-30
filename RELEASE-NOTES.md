# Release notes

The notes of the release being prepared: what the next release of `delvec`, `delvewright-dsl` or the `delvewright` plugin changes for the people who use it. One entry per line the release names, headed by the release's title (`## delvec 1.15.0`); the release workflow publishes the entry as that Release's notes, below the opening it reads from the tree, with a link to everything merged since the previous release of the same line. Every change ever merged is in that link; an entry holds the ones worth telling.

Each of the three lines is released on its own clock — a plugin release needs no engine release — so the pull request that prepares a line's release writes that line's entry from the changes merged since the line's previous release, and drops the entries of releases already published. The published GitHub Release keeps each version's text; nothing accumulates here, and a release whose version has no entry here is refused.

An entry is a summary, and `tools/ci/check-release-notes.py` holds it to that: a short `### Highlights` section, then the changes as bullets under at least one `### <group>` — the Keep a Changelog kinds (`Added`, `Changed`, `Deprecated`, `Removed`, `Fixed`, `Security`) or the areas of the engine they touch — within the ceilings `tools/lib/release_notes.py` states, every line written for the reader: a line that is a merged change's own title is refused, and so is an entry for a version the tree has moved past. A closing paragraph may say what the entry leaves out.

## delvec 1.21.0

### Highlights

- An act that cannot be taken back asks first: everybody present answers, and it happens once all have said yes. One no stops it with nothing done.
- The wait after a fall can belong to a part of the story: a fall on a stroll costs nothing, one in the siege does.
- A large map builds cold in about a third of the time and under half the memory: one town on 14 threads took 20 minutes and 10 GB where it took 60 minutes and 23 GB.
- A pit covered with bars that a player can fall into and not leave is refused.

### Added

- `confirms` in the quests document and `confirm` on the act: a dialogue option, a shop offer, a trigger, or an `interact`, `reach-anchor` or `when` objective. The question stands in the chat with two answers to click, a line above the hotbar says how to answer and who is still waited for, and a player alone is asked once more. `DW1198` and `DW1199` refuse a question that cannot be asked as written.
- `answer`, an input of a play: yes or no to the question the act before it asked. The bot answers for every member of its party, and generated tests hold a question to a yes, a no, a player who leaves and the end of its time; an act behind a condition of your own content is named as untested, and a play is how you cover it.
- `respawn_wait.when`: the flags under which a fallen player waits.
- The leave proof prints what became of every fall it found no landing for, as `DW0921 falls:`.

### Changed

- The leave proof judges the places among bars: a floor so close under a hatch of bars that they stand round the body is flown at the bars' own posts, and a stack of bars is fallen through from its top. A campaign with such a pit is refused where it built before.
- The build shares what its worlds hold alike, asks each question once and runs independent questions side by side. What a player loads is the same on every thread count.
- On Linux the build limits how much freed memory the system's allocator keeps; `MALLOC_ARENA_MAX`, where you set it, wins.

### Fixed

- One player waiting to respawn no longer stops every `party` condition of the campaign for the whole wait. With `respawn_wait` declared, a condition is asked of the players in play: one who waits is neither counted nor waited for. A selector inside your own function or predicate is yours to narrow, with `tag=!dw_cutscene`.
- The memory budget no longer runs away on a machine with many threads, where a build of a large map could take several gigabytes more than another of the same map.
- `validation/resource-cost.json` counts what is stored, not the room set aside for it.

The entry leaves out documentation, tests and release machinery, which change nothing in what a creator does. A cold build of a map that size still needs about 32 GB of free disk while it runs.

## delvewright-dsl 0.96.0

### Highlights

- The format can say that an act is confirmed by everybody present before it takes hold.

### Added

- `confirms` in the quests document, and `confirm` on a dialogue option, a shop offer, a trigger and an `interact`, `reach-anchor` or `when` objective: the act asks first, and happens when nobody present is left who has not said yes.
- `respawn_wait.when`: the part of the story in which a fallen player waits.

## delvewright 1.21.0

### Highlights

- The page pins `delvec` 1.21.0.

### Added

- The page says which choices owe the party a question before they take hold, which do not, and how to word one.
- The page says how to keep the wait after a fall to the fights it is for.

The entry leaves out the release machinery itself, which changes nothing in what a creator does.
