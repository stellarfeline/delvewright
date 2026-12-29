# Release notes

The notes of the release being prepared: what the next release of `delvec`, `delvewright-dsl` or the `delvewright` plugin changes for the people who use it. One entry per line the release names, headed by the release's title (`## delvec 1.15.0`); the release workflow publishes the entry as that Release's notes, below the opening it reads from the tree, with a link to everything merged since the previous release of the same line. Every change ever merged is in that link; an entry holds the ones worth telling.

Each of the three lines is released on its own clock — a plugin release needs no engine release — so the pull request that prepares a line's release writes that line's entry from the changes merged since the line's previous release, and drops the entries of releases already published. The published GitHub Release keeps each version's text; nothing accumulates here, and a release whose version has no entry here is refused.

An entry is a summary, and `tools/ci/check-release-notes.py` holds it to that: a short `### Highlights` section, then the changes as bullets under at least one `### <group>` — the Keep a Changelog kinds (`Added`, `Changed`, `Deprecated`, `Removed`, `Fixed`, `Security`) or the areas of the engine they touch — within the ceilings `tools/lib/release_notes.py` states, every line written for the reader: a line that is a merged change's own title is refused, and so is an entry for a version the tree has moved past. A closing paragraph may say what the entry leaves out.

## delvec 1.20.0

### Highlights

- A campaign with several endings is walked to each of them: every story world the build proves is a path the bot can play, and a run names every ending no walked world reaches.
- The party's fall can be an act of the story: a trigger fires once every fallen member is back, so an ending may rest on it.
- One very large body can be fielded: a wave mob, an actor or a mount states its scale and its resistance to being pushed, and every proof reads that size.
- Release pictures can be staged: a camera places and poses bodies for its own picture, and the build ships none of them.
- A trial sets the story in front of its play step after step, as a party would meet it, and the generated campaign test plays the proven path of every ending.
- A large town builds cold on 4 CPUs and 16 GB of memory, with a peak under 14 GB.
- Players cannot hurt each other, and nether portals stay shut: rebuild a delve made with an earlier version to get both.

### Added

- `triggers[].on: wipe`: the party has fallen and stands again. An ending, a checkpoint or a scene may hang on it, and the bot performs it.
- `attributes.scale` and `attributes.knockback_resistance` on wave mobs, actors and mounts; waves are seated and lanes routed at each body's own size.
- `where` on a `when` objective: an anchor, an NPC, waves, or an ordered list of these with gates, for the compass and the highlight to point at.
- `name_plate: hidden` on an NPC, and the `sitting` pose for the animals that can sit.
- `stage` on a camera of `design/cameras.json`: bodies, block and item displays, poses, held items and moments of a clip for that one picture; `delvec cameras` draws it, and `DW1197` refuses what cannot be drawn, every reason at once.
- A camera may leave out `answers` in a campaign that keeps no design record.

### Changed

- The world a check judges is the one the server holds after a write: drained cells are dry, a laid slab is a slab, the bars of a wall two courses high let nobody through, and a step down needs head room as a step up does.
- A play without its declaration is reported in seconds: the checks that walk the story wait until every missing play is stated, and a line names them.
- A trial covers the body from damage while its stage is set; from the play's first step on nothing protects it.
- `delvec cameras` refuses to deliver a picture that draws the missing texture or the missing model.
- A frame's horizon takes the haze of the distance the frame draws, so distant views are clearer and match a client set to that distance.
- A hung or growing block that is gone on every way a later write can run is not judged against that write.
- Pictures are rendered by Lumenwright 0.5.0.

### Fixed

- A trial no longer lays a late change over what a later step wrote, and no longer loses its body to a wave an earlier step let out.
- A picture taken after a step shows what the story edited there: blocks laid by `apply-edits` and by the campaign's own functions were missing.
- The generated campaign test reaches an ending that hangs on a trigger, a purchase or the end of a scene; before, it drove the objectives alone, in one tick.
- Generated tests no longer turn red on a sound campaign: a wave that arms some of its bodies, an objective whose completion takes its own block away, and a watching body turned by its arrival are each read for what the campaign declares.
- A generated test leaves the world as it found it: the blocks its story changed are laid back and nothing it started runs on, so the order of the tests decides nothing.
- The bot's own lines no longer appear in every player's chat.
- The bot swims a leg that water has come to stand on, waits out what earlier steps started, and passes over a play whose end has already come about; each is printed and counted.
- The written-world check holds what fires by itself at load.

The entry leaves out documentation, tests and release machinery, which change nothing in what a creator does.

## delvewright-dsl 0.95.0

### Highlights

- The format can say that the party has fallen and stands again, and how large a body is.

### Added

- `on: wipe` for a trigger: it fires once every fallen member is back.
- `attributes.scale` and `attributes.knockback_resistance` on wave mobs, actors and mounts.
- `where` on a `when` objective: an anchor, an NPC, waves, or an ordered list of these with gates.
- `name_plate: hidden` on an NPC.
- The `sitting` pose, for a body whose kind can sit.

### Changed

- A step down asks for the same head room as a step up: both columns must hold a body standing at the higher floor.

The entry leaves out the Rust API's internal moves, which change no document.

## delvewright 1.20.0

### Highlights

- The page pins `delvec` 1.20.0.

### Changed

- The page is proven against `delvec` 1.20.0.
- Whether a translation or picture service has its key is answered by the tool itself (`--check`), read from the settings a run would use, so a key under a name of your own is found.
- The page names the party's fall, a body's size and where a condition happens among what a quest can do.

The entry leaves out the release machinery itself, which changes nothing in what a creator does.
