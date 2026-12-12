# Release notes

The notes of the release being prepared: what the next release of `delvec`, `delvewright-dsl` or the `delvewright` plugin changes for the people who use it. One entry per line the release names, headed by the release's title (`## delvec 1.15.0`); the release workflow publishes the entry as that Release's notes, below the opening it reads from the tree, with a link to everything merged since the previous release of the same line. Every change ever merged is in that link; an entry holds the ones worth telling.

Each of the three lines is released on its own clock — a plugin release needs no engine release — so the pull request that prepares a line's release writes that line's entry from the changes merged since the line's previous release, and drops the entries of releases already published. The published GitHub Release keeps each version's text; nothing accumulates here, and a release whose version has no entry here is refused.

An entry is a summary, and `tools/ci/check-release-notes.py` holds it to that: a short `### Highlights` section, then the changes as bullets under at least one `### <group>` — the Keep a Changelog kinds (`Added`, `Changed`, `Deprecated`, `Removed`, `Fixed`, `Security`) or the areas of the engine they touch — within the ceilings `tools/lib/release_notes.py` states, every line written for the reader: a line that is a merged change's own title is refused, and so is an entry for a version the tree has moved past. A closing paragraph may say what the entry leaves out.


## delvec 1.19.1

### Highlights

- The critical-path bot no longer fails a click the build proved. It stands where the build proved the click, at the centre of its stance, before every act aimed from there.
- A riderless vehicle that something pushes off its mark is seated again, so a boarding click proved against the mark still lands.
- The critical-path bot answers an NPC the way a player does: it opens the dialog and presses only a button that dialog shows. A talk-to step whose button is not on screen now fails the bot run instead of passing.
- The build refuses a talk-to step that a later scene can leave unanswerable: it judges every state the quest flow can settle in while the step is pending, so an order of play that hides the step's button is caught at compile time (`DW0858`).

### Fixed

- The bot brings its body to the centre of the stance before a use on a block, a use or a blow on a body, and a mount, as it already did before a look. A click the build proved from the centre no longer misses the body from a hand's breadth beside it; the festival town's boat is the case that failed.
- A riderless vehicle declared `at-its-mark` that is pushed off its mark, even by a hundredth of a block, is put back within a re-seat period (100 ticks); a body wading into a moored boat's water no longer leaves it where the boarding click misses. The generated re-seat test now shoves the vehicle and checks it returns.
- The bot presses a dialog button only when the dialog on screen offers it. A step whose button is not offered fails with the dialog id, the buttons offered and the one wanted, rather than passing by typing the trigger; the build's critical path now carries the shortest chain of buttons from the node a click opens to the one wanted.
- `DW0858` judges every state the quest flow can settle in while a talk-to step is pending, not any one reachable state. A begun quest is never un-begun, so an NPC that falls to a later quest's scene stays there; that order of play is now refused, naming the begun quests that override and the `"unchanged"` remedy. `validate` prints how many objectives were judged and how many settled states were checked.
- A missed pick at a body states the eye, the look, the aim, the target and the distance at which the ray enters the target's box, so the failure says where it stood and what it missed.

The entry leaves out documentation, tests and release machinery, which change nothing in what a creator does.

## delvewright 1.19.1

### Highlights

- The page pins `delvec` 1.19.1.

### Changed

- The page is proven against `delvec` 1.19.1.

The entry leaves out the release machinery itself, which changes nothing in what a creator does.
