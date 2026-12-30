# The gallery

One campaign, holding at least one instance of every content-visible surface the
Delvewright DSL declares. It is built on every pull request, and it is never
played, released or staged.

It exists so that a new authoring surface meets something built to receive it. A
surface no campaign exercises is a surface nothing has ever compiled end to end,
and that is not a hypothetical: the rest of the authored corpus — the campaigns
and the fixtures together — writes only a part of what the DSL declares. The
gallery binds **all of it**: every unit written, or proven refused by a probe
the engine really rejects, and none left over.

**The coverage numbers are not written on this page.** The unit set is enumerated from the
compiler's own `schema --stage all` export, which moves whenever the DSL does,
so a count typed here would be a measurement with nothing behind it. The gate
states it, on every run, and that line is the count:

```
gallery coverage: <N> unit(s) enumerated, <N> bound, <N> refusal-proven, 0 in NEITHER state.
```

The last figure is the one that matters: anything in neither state is a
declared surface nothing has ever compiled, and the gate fails on it.

Surfaces do fail when something first reaches them, which is the whole reason
this campaign exists: an ambush and a named mob drop could not compile at all, a
generated flag-gate test could not pass, and a one-waypoint lane emitted a march
test asserting an index it had no way to reach — each found here, by binding it.

## Reading it

Every element is named for what it is, not for what it binds. Walk it in the
order a player would:

| Where | What it holds |
| --- | --- |
| `world.json` | the hall, its lighting and mitigation, the boundary, the declared languages, and its sky stated in a designer's words: a new moon just risen (`{"moon": "just-risen", "phase": "new-moon"}`, day 4 — every build's `clock:` lines say where each stated time puts the sun and the moon); and three atmospheres (spec-0080): `atmosphere/frost-hall`, which sets every one of the twenty attributes an atmosphere admits — a spaced `music.overworld.frozen_peaks` among them — and is carried by the hall from the first tick; `atmosphere/the-reckoning`, the frost hall's sky with one difference, its music, a single-file disc that replaces whatever plays and loops back to back, which the marshal's beat paints over the whole hall after a `stop-sound music` cuts the frost hall's track (spec-0109: a story stage moves the music by repainting the place); and `atmosphere/still-air`, a declared silence that fades whatever plays, which the vantage trigger paints over the east bay and the counter paints back off the whole hall; its ground states its music too, a silence that lets a playing track run out (`horizon: {base: void, attributes}`), and every build's `music binding:` line counts what each of those biomes plays; and and the one vanilla texture the delve replaces — stone bricks, the annex tiles' walls and the hall's tread courses, drawn in one flat colour from `textures/hall-stone.png` so a render shows which block the pack changed — with the pack declared required, and the drowned's outer layer, painted from `textures/drowned-wrap.png` on the boxes that model really builds — the base positions, grown — which is where a mob's second layer reads (spec-0097); and the seconds a fallen player waits before rejoining the party |
| `npcs.json` | five speaking parts — a quest-giver, a gatekeeper, a counter, a drill officer and a copyist at the wall desk who never looks up, a husk who answers a blow with her own line (spec-0119); the quest-giver is a mannequin that hides its cape layer, and the standard bearer in `quests.json` hides the other six, so every overlay layer a mannequin can hide is written once (spec-0097); the Groom sits with no name over their head, and the Marshal's name floats at every distance (spec-0153) |
| `classes.json` | two kits, one carrying a flask (what a bonfire rest refills) |
| `quest-plan.json` | four quests and the branch point the fork opens |
| `quests.json` | the bulk: objectives, effects, waves, actors (a barded and saddled horse among them), traps, triggers, a shop, a shortcut, a stake, a timed gate, three killing volumes — one of them the pit under the terrace annex, live from the beat that clears the lid over it (spec-0088) — and twelve named datums of which one — the tokens — stands on the sidebar (`display: sidebar`, spec-0076); the hearth's two buttons, like every shop offer and some dialogue options, hover a tooltip saying what pressing them does (spec-0078); and the guidance surface (spec-0093): every objective kind states its `announcement`, the two reach objectives at the end of the hall and over the well are quiet (`announcement: hidden`, the first unmarked too), the ferry deck states both `shown`, and the valley overlay's whole campaign is quiet by `guidance` with its far corner opting its marker back in; the ferry's tiller and the cabin's are levers (`triggers[].prop`), the block the party uses and vanilla reports, so no hitbox stands there; the walk down to the ferry and the crossing to the cabin are walked crouched (`stealth` on `obj/board-the-ferry` and `obj/cross-the-strait`), and the tiller press performed in front of the crossing is walked crouched with it, so the exported path carries `sneak` on all three steps; the walk to the ferry steps down a block and takes a declared jump, two moves a crouched body cannot make, so its leg exports both hops in `stand_ups` and the bot makes them standing; the label under the case is a sign, a visible thing vanilla reports no use of, so its hit area is fitted over the sign; the stone beside the hearth is a stone slab, the thing the `strike` hits, and since the slab's sides lie on its cell's faces its hit area stands one hundredth of a block past them, so a swing at the slab reaches the hit area and not the slab (`DW1013` judges every hit area the gallery places); and the counter's third bark carries two styled spans, one obfuscated and one coloured, which its zh-cn row places in the Chinese order (spec-0096); and the item holders the hall carries (spec-0111): a glow frame on the reliquary wall holding a named map (`loot/map-frame`, its `slot` `contents`), an armour stand beside it wearing a helmet and holding a sword (`loot/sword-stand`, each stack naming its slot), a plain frame on the near hall's south wall the critical path's `obj/take-the-seal` takes from (`holder`), an empty frame beside it that the census prints frozen, and an empty brewing stand beside the long gallery's filled one — two holders whose contents show, exempt from the scenery rules; and one task that can be lost (spec-0133): the climb to the mezzanine has 700 ticks from the moment it opens, a bar counts them down, and if they run out the loft's lamps go out (`on_expire`: a line, `flag/loft-went-dark`, and a `despawn-wave` of the lane the far hall seats at its end), the climb settles **expired** and the hall goes on — the far hall's epilogue reads the flag, so the build exports the world in which the climb lapses and the bot walks it by waiting; the valley overlay starts its two clocks at its quest's start and at the warden's question; and one task the story can lose: a bat drops from the rafters when the long gallery is walked, and a player who kills it fails the climb (`on_kill`: its journal line, `fail-objective`, a line) — the climb settles **failed**, nothing of its completion or its expiry runs, and the hall goes on; the build exports the world in which the bat dies, its kill performed in front of the climb's step and the climb given none |
| `quests.json`, the conditions | ten declared tests the story reads (spec-0145). Three restate a term their gate sites already read, so `requires_conditions` stands at a site of every gate consumer — an objective of each of the six kinds, an effect's, the lid pit's and the heartbeat's `when`, a trigger, a trap, a dialogue option, a cast placement, a shop offer and a loop — and the build is the same hall: `condition/hall-unsealed` (`unless` the hall's sealed flag), `condition/labels-unread` (the labels read at most 9) and `condition/lid-fell`. `condition/muster-mustered` and `condition/aboard-the-gull` read the two censuses and are the conditions of the two `when` triggers that are acts; `condition/hall-opened` reads the hall's open flag, and its `when` trigger is a consequence, credited by every walk with no step performing it. `obj/raise-the-seal` is a `when` objective on a member's condition — standing in the hall with the seal in the main hand, a place and a held item — and `obj/hear-the-hall-fall-quiet` one on the muster's cleared flag alone, whose title is read against no act. `condition/count-kept` reads a score the Curator's Count keeps in its own function and `condition/spark-landed` the score the Tide Spark keeps: opaque, and each stated by a play (below), so `obj/land-the-spark` waits on the second and the count's `when` trigger is an act; the consequence's second line, gated on the count, is read at its worst. The Count's tally reads `condition/hall-unsealed` by its `score` name. The build's `condition binding:` line counts all of it, and the generated `condition_<id>` PackTest drives each derived condition true and false through the world and the story. Each of the five `when` objectives says how a player is led to it (spec-0154): the seal's points at the Curator and lights them, the quiet hall's is a list — the muster's own ground while `condition/muster-mustered` holds, then the muster and the lane patrol, resting at the march — the spark's follows the hen and rests at the slip, the target's points at the target, and the plate's is off the compass. |
| `quests.json`, the plays | two statements of what the campaign's own content does (spec-0147), each step with a `note`, and each tried green on the pinned game by the `gallery trials` job (spec-0149): between them every input a trial makes is performed on foot and, where the kind allows, in the saddle, beside a granted walk and granted acts. `play/land-the-spark`, awaited by `obj/land-the-spark` at the end of the long hall: take the Gallery Blade and, from the bank, strike the frog `obj/row-the-basin` puts on the west rim — a `vulnerable` actor, so the blow hurts it and the Tide Spark's `post_attack` counts it, and given 20 health so it stands through the play's two blows —, board the Gull, row her to `anchor/long-hall-mid-basin`, and from the seat look at the frog, take the rod in hand, wave it, lay a hand on the slip's stone (`anchor/long-hall-slip-stone`, the rim block itself), reach out to the frog, strike it with the blade, let an arrow fall over the side and wait; then come ashore, walk back up the slip, hop, leave the hen's feather on the slip, and be granted the walk to the yard's middle lane and the crate's last cod — a `given` with a term of each of the gate's four fields, a mounted leg that rides, the blade every class's kit carries, and on the critical path a jump, a drop on foot, a granted walk and a granted act, so the gallery bot makes every case of the alphabet (spec-0150 §9). `play/keep-the-count`, awaited by the count's `when` trigger, which sets `flag/count-reached` for the reliquary's west bay — a flag only that elective act sets, so `branch-point/count` declares the fork: a granted walk into the east bay, a look up at its canopy, the bow drawn at it (the Count's own advancement `count/sighted` answers a drawn bow with a mark), a granted bow draw that yields a slip, a bucket of water used on the bay's tadpole (`count/scooped` answers the filled bucket with a mark) — a body no objective is owed, so the play and `obj/scoop-the-axolotl` may come in either order, each with a bucket of its own; the bucket it yields is one the pinned game's table reads — a granted use of an arrow on the hall moth and on the canopy, a hand on the canopy stone, a crouch, a hop, a release, the slip dropped, and a granted blow on the moth that shakes a feather loose. The Count stands at one mark when the play begins, so the two marks it answers are what bring it to three. The build's `play binding:` and `trial packs:` lines count every performance and every pack, and its `premises:` line says what the last trial run left; the gallery is never staged |
| `quests.json`, the confirmations | four questions everybody present answers before an act takes hold (spec-0156), one on every kind of act: `confirm/your-answer` on the Marshal's two answers, which decide the branch; `confirm/the-lid` on lifting the reliquary's lid; `confirm/no-going-back`, asked for 30 seconds, on the counter's key, the sluice lever, the works' plate, the step into the empty basin and an arrow loosed from the Gull, which `play/land-the-spark` refuses on the bank and agrees to from the seat; `confirm/loose-at-the-canopy` on a bow drawn in the east bay, which `play/keep-the-count` refuses once and then agrees to. Each act has four generated tests |
| `quests.json`, the copyist in the Long Hall | the Long Hall opens in the same tick as the Reliquary, and the two quests' `cast` ledgers both name every NPC. The copyist's Long Hall entry is a list, one placement per branch: a new bark for a party that walked past the label (`forbids_flags`), then `"unchanged"` for one that read it (`requires_flags`). `"unchanged"` claims nothing, so a party that read the label hears the line she had before the Long Hall opened, never a copy of the Long Hall's other placement; the generated `cast_ladder_copyist` drives that branch on a server and asserts the line carried forward |
| `dialogue.json` | one tree per NPC; the Curator's carries the fork, and the Marshal's carries the two scenes it leads to — a pair of nodes no option leads to, reached only because the quest's `cast` ledger opens one of them per branch; the Curator says what the Long Hall is before the Marshal sends the party to it, the one told name a later line uses (`DW0982` binds to it) |
| `world-edits.json` | the annex's piece-verb batches, the shards stamped by `fragment`, the barrier course, and the batches that dress the floor, lay the hearth — a lit campfire on the rest point's own cell, so a respawn is seated on the floor beside the fire, on the side the party walks up from — open the vault and rough the lane |
| `geometry-brief.json` | four numbers out of the hall's own brief, the kind a site plan is later held to |
| `layout-graph.json` | the same hall stated as nine places and seventeen connections, before any coordinate — three doors shut by bars through the wall because the hall really has three — each a `walk` whose `gating` names what opens it, a stair and a drop that close a loop, a sightline to the loft, and one place deliberately off the mandatory spine |
| `overlays/site-plan/` | the same places given geometry, and then a whole map DERIVED from it: a region, a box each stating only its extent and plane, ONE pinned corner, a seam per connection stating which face of its `a` box it sits on, where along it and what the crossing is (the compiler derives every other corner and every sill — spec-0059; `delvec validate` prints the corners), an `open` fill over a generated heightmap with the rock and the sky the whole owns — its surface rules (`fill.strata[]`, spec-0127 §2.2) putting a small oak wood on podzol in the region's south-east corner, where no place stands and the night relight still sites a torch under every crown, and stone on its steep patches — a declared roof over the annex, whose program draws its own walls and gable while the yard stands as a faced plinth over the falling terrain (spec-0098), its three sides away from the far hall declared open onto a green raised level with its paving, and the causeway's two long sides open onto the same green (`sides`, spec-0123 §5: each side is judged whole as a way, `O = 5` in `clear-width.json`); the far hall split by a screen wall into two spaces joined by a closed oak door the critical path walks through, its column clear in the same ledger (spec-0123 §3.1); a plank gantry hung over the yard (`base: {"aloft": 0}`) that owns no ground, climbed from the yard on a ladder through its deck and walked to a small lookout hung at its far end, and eight comparisons holding all of it to its own written brief. It carries its own world, cast, quest layer and translations, because a campaign has ONE placement authority and the primary's is `areas[]` — so at this point of the campaign nothing describes a block, and everything a body meets is derived: the floors it walks, the doors it is stopped by, the stair it climbs, the anchors the quests bind to. Inside one place, too: the causeway's program raises a lookout on a stone stand and a crow's nest over it, reached by two ladders stacked one on the other — the first tops out on the foot of the second — which its spatial contract declares as three spaces and two `climb` edges: two floors of one place are two spaces, each ladder is proved both ways on the body's climb moves, and the critical path climbs the stack to the crow's nest (`obj/climb-the-crow`), so the exported route carries two one-column climbs each way. Its factor, whom the route brings the party to from behind the annex stand's facing, declares a watch of the nearest player within 4 blocks, so it turns to the party as they come into reach to talk (`DW1025`); declaring none, it would watch within 8 by default. The curator declares one too: the party reaches the near hall's stand side-on, at the edge of what `DW1025` admits, and a detailed variant of the place puts it behind. Every connection the graph gates is built shut (spec-0107), one of each kind: the west door from the near hall shut by an iron door, whose bar is declared as the door's lower half and whose upper half the engine derives over it (`compiler::region_fill`), opened at the near hall's beat; the annex chute's arch barred until the near hall's quest is done, the loft stair's head barred until the muster is cleared (opened from the far hall's side), the shaft's hatch in the near hall's floor (a closed iron trapdoor in the hole's upper half) and the cover over the undercroft ladder's hole (a closed iron trapdoor lying on the course above the hole, so the ladder keeps its top rung) — each a floor that holds the body standing on it, which iron bars laid flat are not (probe `a-hatch-of-bars-a-body-falls-through`) — shut until the same beat; each piece that owns a bar ships it as a gate. So the far hall is not reached round the story doors, and `DW1011` judges the west and centre doors rather than counting them as a way round; the chute, the crawl, the shaft and `east-door` close loops and are declared `shortcut`, and the same holds in the solid overlay. Every unwalled side over the falling terrain — the yard's three and the causeway's two — is met by the land in steps (spec-0138: a shoulder at the floor course, then one block every two columns, rounded at the yard's corners and turned at its wall ends), and two scenery places show the rest of that surface: `node/crag`, a lookout fifteen courses over the ground east of the far hall on a bank declared five blocks a column (`grade: {rise: 5, run: 1}`) with the bank's seeded noise, and `node/dais`, three courses over the ground west of the annex with every side `sheer`, its faces left standing; `validation/grade.json` states what was moved |
| `overlays/site-plan-solid/` | the same seven places carved in rock: the plan states `fill: solid`, so every cell no place claims is deepslate and the exit's sky is a declared clearance well, and a one-cell clearance keeps the vista's air open through the rock between the near hall and the loft. It is its own campaign (`gallery-rock`), so its places — every one detailed from `programs/` by `delvec detail`, because a stand-in never ships — are frozen as `gallery-rock-<place>` and never share a name with the open point's pieces. Beside its open sibling it shows that the kind of site is the plan's declaration (spec-0098); its factor and curator declare their watches for the same reasons as the open point's (`DW1025`) |
| `overlays/valley-site/` | a SITE placed: one area bound to one prefab on `horizon: valley`, which is the other way a campaign states how big its map is — the map IS that piece, so its declared region is the extent the surround rings. `gallery-bank` is what a site is: three courses of island mass, a bank of grass out to the box's own edge, a walled court on top. It is seated by its WALK PLANE, so the bank's top course is the valley's gap floor and a body walks off the piece onto ground the horizon built; and it carries both halves of `DW0885` at once, the courses under the bank buried by earth and the parapet above it answered by four `shown_faces`. It carries its own cast and quest layer, because its one area is not the primary's two |
| `l10n/zh-cn.json` | the second language, so the sidecar surface is real rather than declared |
| `render-plan.json` | the view set the gallery declares, so a shot that vanishes is a red |
| `area/annex` (in `world.json`) | a three-tile chain assembled from `pool/gallery-annex` — what binds the piece verbs |
| `overlays/` | parameter points — settings that take one value per world |
| `probes/` | documents the engine **refuses**, each naming the diagnostic |
| `baseline/` | the expected-warnings ledger — the one baseline document committed; the emission baseline is computed in every CI run from the merge base and the head, both built from source (ADR-0034) |

The hall itself is generated, not committed: one stone room 31 × 31 across,
split by a wall with five barred openings in it — the story gate, the shortcut
door, and three doors on clocks, each opening onto a roofed closet on the near
side, so that while the story gate is shut nothing a body does gets it into the
far half (`DW1011`) — and a mezzanine in the far half whose stair is missing
its treads. When the muster is cleared the story gate comes down again, and the
same beat moves the checkpoint to where the muster stood in the far half,
where the way goes on: a party that dies after the reseal comes back on the side it is still
owed. The near half, hearth and pits included, is behind the gate from then
on, unless the party pulls the side door's lever on the far side and opens the
shortcut back.
Beside it the generator emits a small
**annex tileset** — four 7 × 6 × 7 boxes and a pool — plus a 3-cube **shard**
that exists only to be stamped by `fragment`. The annex is deliberately plain:
its job is the ASSEMBLY, and a tileset with interesting rooms would make the
placement harder to read without binding one more unit. Each tile carries one
anchor at the middle of its floor, which is what gives a camera pointed into the
annex something the campaign declares to frame. Its anchors are named for their
purpose — `anchor/hearth` is where you come back to life, `anchor/muster` is
where a wave forms up — and the generator prints a one-line `note` beside each
one, so the piece explains itself without the campaign in hand.

Four fights pay for their kills (`on_kill`, spec-0074), one of each shape the
bundle takes, and each writes a datum the hall already reads: `wave/muster`
comes back after every rest and pays `every-kill` into the killer's `tokens`;
`wave/lane`, the boss lane, is re-seated only while it stands and pays
`first-kill` into the party's `bounty` purse; `actor/hall-moth` pays
`first-kill` into the killer's `keepsake`; and `wave/edge`, which nothing seats
twice, states no `fires` and pays the killer's `relics`, with a chime gated on
the bounty — the bounty's only reader. The bounty is also the purse that
stands (`display: sidebar`, spec-0076): a party datum, so the sidebar shows
one line under its name, the party's shared value, which
`state_bounty_stands` moves on the pinned server. The generated `kill_pays_*` templates run
each one on the pinned server with a PackTest dummy credited by vanilla's own
`player_killed_entity`, beside a death nobody is credited with, every compiler
removal, and a rest.

Three valves stand on the near hall's north wall, levers on the floor, and the
counter waits on them through a flag: `obj/reach-the-counter` reads
`flag/valves-turned`, which `trigger/valve-third` sets behind a `when` on
`state/valve-round equals 2` — a datum only `trigger/valve-first`,
`trigger/valve-second` and `trigger/valve-third` write. Each answers only in its
turn, and the second and third put the round back to 0 when pressed out of it.
The document declares them third, second, first. The plan replays every press
the way the datapack runs it, line by line, and the path presses first, second,
third, so the press that pays the flag is made where its gate holds. The
counter waits on the Warden too: he does not answer a blow, but a blow tells him
(`trigger/skip-the-label`, a `strike-npc` on `npc/warden`, sets
`flag/warden-told`), so the path strikes him before it reaches the counter. A flag no
press sequence can set is not credited (`DW1080`). The bay door, on the optional
reliquary strand, reads `state/bay-knocks at-least 2` directly, which only the
knocker writes; an objective's numeric gate no press sequence can open is
refused (`DW0985`).

One place in the hall is climbed to, and a ladder is the only way up. The ferry
cabin's roof stands four courses over the far hall's floor, past any step or jump,
and four rungs hang on the cabin's east wall, facing east. After the party crosses
the strait and is carried back out, `obj/climb-onto-the-cabin` sends it up the
ladder onto the roof (`anchor/cabin-roof`) and `obj/reach-the-end` sends it back
down once the exit has been sighted from the roof through a spyglass
(`trigger/sight-the-exit`, a `use-item` within two blocks of the roof's anchor
that sets `flag/exit-sighted`; every class's kit carries the glass) — so the route proof climbs both ways, the exported legs carry a `climbs`
entry each, and the bot drives both climbs rather than walking them (spec-0099).
Turn the rungs to face into the wall, with the open hall behind them, and the
world no longer keeps them: the build is refused `DW0991`, naming each rung and
the sturdy face it lacks (`probes/a-ladder-with-nothing-behind-it`).

The far hall has a **listening floor** (spec-0100). A sculk sensor is set into
the floor course beside the walk off the loft stair to the ferry deck, so every
footstep on that stretch clicks it; four courses south of it a shrieker stands
on the floor with summoning off, close enough to hear the click, and answers a
player's footstep with sound and particles and nothing else. At the foot of the
long gallery's stair a calibrated sensor faces north with air behind it, so its
filter stays open and it hears every vibration within sixteen blocks; it is more
than eight blocks from the shrieker, so only the plain sensor wakes it. Nothing
in either sensor's reach reads a redstone signal. Over the near hall's roof, in
the solid stone, a sculk catalyst is sealed where no body can stand within eight
blocks: the build states the nearest body cell and its distance. The waypoint
export carries the plain sensor and its shrieker on the legs that walk past them
and the calibrated sensor on the legs up and down the stair, and the bot asserts
each click and shriek and closes the run with `[sculk] darkness 0, warden 0`.
A mob's footstep sets the sensor off and a shrieker answers only a player, so
the build predicts the shriek only on a leg no free body loose then can reach
the sensor on. The walk to the Marshal is that leg: the muster forms up only
once she has the party's answer, and the rafter spider's ambush is sprung only
later, on the long gallery. The climb onto the cabin and the walk to the exit
carry the sensor and withhold the shriek, naming the muster and the spider —
the spider's `despawn-actor` fires at the muster's clearing, before the ambush
that looses it, so it stays in the hall.
A third sensor is set into the near hall's floor two cells south of the walk
along the valves. Two legs pass within its earshot without predicting it: the
walk from the emeralds to the first valve and the walk from the third valve to
the counter, each walked only on cells from which the party could finish one of
its two steps (a chest or a lever is used from 4.5 blocks, the counter is a
volume), so neither is a walk the party must make. The first leg, from the
arrival to the curator, and the walk from the arrival to the marshal pass it on
cells no step completes from, and carry it.
Four probes each refill one cell: the shrieker with summoning on (`DW0998`), the
sensor caught mid-click (`DW0999`), an iron door in the floor beside the sensor
(`DW1047`), and a catalyst set into the near hall's floor (`DW1001`).

Every block the build writes is one the server keeps (`DW1002`): the build judges
each block whose pinned `canSurvive` rule asks a neighbour for something — the
hall's hanging lanterns, the torches and lanterns the relight pass sites, the
cabin ladder, the floor levers the triggers set, the stamped shards' standing lanterns — against
the neighbours the world gives it, and prints the count on the `attached
blocks` line. The lidded pit and the west well each carry a wall torch on their west wall,
because a lantern hung from the lid would fall with the lid. Hang a lever on a glass
pane's side and the build is refused, naming the lever, its cell and the full
face the pane does not give (`probes/a-lever-hung-on-a-pane`). The build also
lays the load one write at a time, as the server runs it, and prints the
`write sequence` line: leave a block of gravel three blocks over the near
hall's floor and the build is refused, naming the gravel and the air under it
when the world build has run (`probes/gravel-left-over-air`). And it lays every
write the load does not run — the props, the gates, the collapse, the beats
nobody has to play — at once, and prints the `runtime writes` line: the case's
button stands on the pedestal (`stone_button[face=floor]`), where the bare
button would hang on a wall north of nothing. Have the plate trap's payload, or
only `branch/skipped`, clear the pedestal column and the build is refused,
naming the button and the air it may stand on: a fill clears from the bottom
up, so the server drops the button as an item
(`probes/a-trap-that-takes-the-case-button-floor`,
`probes/one-branch-takes-the-case-button-floor`).

One place in the hall is found rather than named, and it is the only one: the
cell a body arrives at. `anchor/arrival` is named like every other place and is
the entry because it declares the entry **role**; ten cells down the same floor
stands an anchor called `spawn`, which is the compatibility spelling the
compiler falls back to for a piece older than that role, and which nothing in
the campaign binds. The pair is the element: with the role declared the party
arrives at `anchor/arrival`, and taking the role away moves `setworldspawn`, the
first-join placement, the checkpoint seed, both class-apply teleports and the
first player-POV frame onto the decoy, in a campaign that still builds. A gallery
element that cannot fail when the surface it covers is removed is coverage in
name only.

## What the engine refuses

`probes/` is the half worth reading if you want to know what this engine checks.
Each probe is a committed document that a creator might reasonably write and that
the engine says no to, with the diagnostic it says no with. Most are refused by
`delvec validate`, which reads the documents; a rule about GEOMETRY has no verdict
until the anchors resolve, so those are refused by `delvec build` instead, and a
probe that ships a program is refused by `delvec detail`, where the program is
entered. The table says which. Some name no surface at all, and that is the point of them: both
halves of what they write are perfectly legal, and what the engine refuses is
holding them at once.

| Probe | Code | Refused by | What it tries |
| --- | --- | --- | --- |
| `two-placement-authorities` | `DW0839` | `validate` | carrying `areas[]` and a site plan at once |
| `aquatic-locomotion` | `DW0455` | `validate` | declaring a body that swims |
| `peaceful-difficulty` | `DW0468` | `validate` | setting the world to peaceful |
| `a-condition-with-no-test` | `DW1153` | `validate` | leaving the Count's condition with no clause |
| `a-clause-that-runs-a-command` | `DW1154` | `validate` | giving the Count's clause a `run` after its test |
| `a-clause-that-calls-a-function` | `DW1154` | `validate` | making the Count's clause `if function` over its own tally |
| `a-party-condition-that-reads-itself` | `DW1155` | `validate` | making a `party` condition read `@s` |
| `a-condition-nothing-reads` | `DW1156` | `validate` | declaring a condition nothing gates on, waits on, watches or reads |
| `a-task-waiting-on-a-score-of-the-contents` | `DW1157` | `validate` | making the far hall's quiet wait on the Count's own score |
| `a-task-gated-on-a-place` | `DW1157` | `validate` | gating the Curator's talk on a member standing in the annex |
| `a-flag-read-as-zero` | `DW1158` | `validate` | reading the lid's flag as `matches 0` |
| `a-clause-the-game-does-not-parse` | `DW1147` | `validate` | writing a word `if score` has no node for |
| `a-condition-on-a-block-the-game-lacks` | `DW1148` | `validate` | testing the pedestal for a block no registry holds |
| `a-condition-over-a-condition` | `DW1146` | `validate` | reading one condition inside another's clause |
| `a-write-through-a-story-name` | `DW1150` | `validate` | setting the hall's flag through its `score` name in a function |
| `a-gate-on-a-condition-nobody-declared` | `DW0112` | `validate` | gating the label's trigger on a condition no entry declares |
| `a-members-condition-on-the-partys-gate` | `DW0503` | `validate` | gating the lid pit's kill on a member's condition |
| `a-condition-that-contradicts-its-gate` | `DW0847` | `validate` | asking the bread offer for at least 10 labels under a condition of at most 9 |
| `a-when-trigger-with-a-place` | `DW0194` | `validate` | giving the Count's `when` trigger an anchor |
| `a-flag-only-a-free-trigger-sets` | `DW0203` | `build` | resting the reliquary well on a flag only the Count's free trigger sets |
| `a-way-only-a-free-trigger-opens` | `DW0548` | `build` | laying the loft stair's treads from the Count's free trigger instead of the bone's beat |
| `a-when-in-a-box-nobody-stands-in` | `DW0850` | `build` | asking the seal to be held in the hall and the long hall at once |
| `a-wait-timed-from-its-own-start` | `DW1086` | `validate` | starting the far hall's quiet's clock at the quiet itself |
| `a-piece-the-library-does-not-hold` | `DW0856` | `validate` | binding the hall to a piece whose name is one letter wrong |
| `a-gate-two-areas-provide` | `DW0857` | `validate` | binding the annex to the hall's own piece, so both areas provide one gate anchor |
| `a-question-nobody-answers` | `DW0858` | `validate` | asking the party to talk to somebody the same quest declares silent |
| `a-piece-that-is-not-its-frame` | `DW0843` | `validate` | seating a piece that does not fill the box the map gave it |
| `a-horizon-with-no-map` | `DW0855` | `validate` | declaring a horizon with nothing for it to ring |
| `a-clock-nobody-explained` | `DW0860` | `validate` | arming a stealth clock that bites before its own instruction can be read |
| `a-barrel-in-a-row-of-barrels` | `DW0861` | `validate` | adopting a container the piece placed without naming what is in it |
| `a-prompt-nobody-sees` | `DW0862` | `validate` | writing a hint on an objective with no title to carry it |
| `a-fight-nobody-points-at` | `DW0863` | `validate` | requiring a fight and saying nothing about where it happens |
| `a-clue-in-an-optional-bay` | `DW1137` | `build` | resting a main-line valve on a hint only an optional quest shows |
| `a-clue-read-after-the-step` | `DW1137` | `build` | resting a step on a record the story writes two halls later |
| `a-clue-that-names-no-text` | `DW1136` | `validate` | resting a step on the record of an objective that has none |
| `a-bar-in-a-colour-the-game-lacks` | `DW0911` | `validate` | drawing a boss bar in `crimson`, a colour the pinned game's `bossbar` command does not list |
| `a-bar-over-a-body-nothing-can-hurt` | `DW0909` | `validate` | hanging a health bar over the usher, a body nothing unleashes and nothing can hurt |
| `a-zombie-that-digs-out` | `DW1081` | `validate` | making the sleeper on the long hall's porch a zombie that still enters the way its kind does — a kind with no entrance the engine knows |
| `an-entrance-nothing-unleashes` | `DW1082` | `validate` | removing the porch beat's `unleash-actor`, so the sleeper's `entrance` and `outrun` describe a body that never comes |
| `a-puppet-for-a-body-that-digs-out` | `DW1083` | `validate` | writing a `spawn-actor` for the sleeper ahead of its unleash, a puppet for a body that enters from nothing |
| `a-bar-with-nothing-to-draw` | `DW0910` | `validate` | removing the muster's bar `title`, when the wave fields two kinds of body and no one name is the fight's |
| `a-body-two-areas-answer-for` | `DW0884` | `validate` | casting the curator at `anchor/lectern` when the annex is bound to the hall's piece and both areas answer to that name |
| `a-face-nothing-stands-in-front-of` | `DW0886` | `validate` | placing the open-topped yard as its own area on a `void` base, with sides nothing buries and nothing declares shown |
| `a-floor-carved-down-to-the-sea` | `DW0344` | `build` | a world edit cutting a three-by-three hole in the hall's plinth course down to the sea's own plane, on an `ocean` base |
| `a-gate-the-party-walks-back-through-after-it-is-sealed` | `DW0485` | `validate` | giving the last mainline beat the main gate as its subject, three beats after that gate is sealed |
| `a-strand-walked-after-the-gate-it-crosses-is-sealed` | `DW0485` | `validate` | giving the optional reliquary's first beat the main gate as its subject: the exported path walks it before the seal, and a player may walk it after |
| `a-key-that-charges-more-than-it-asks` | `DW0901` | `validate` | charging five tokens at the counter that gates on four |
| `a-lane-beside-a-killing-volume` | `DW0891` | `build` | setting the west pit on the near hall's floor beside the chest, so it kills the walked ring around it |
| `a-number-this-engine-does-not-implement` | `DW0102` | `validate` | declaring a `dsl_version` other than the one this engine accepts |
| `a-picture-nobody-looks-at` | `DW0900` | `build` | re-aiming the only camera that answers `concept/morning-quay` at a picture two other cameras already answer |
| `a-picture-nobody-recorded` | `DW0890` | `validate` | deleting the night row from `design.json` while its image stays under `design/concept/` |
| `a-piece-with-no-walk-plane` | `DW0886` | `validate` | seating the shard, which declares no walk plane, on an `ocean` horizon |
| `a-place-cut-below-the-sea` | `DW0886` | `validate` | standing a site-plan place two courses under the sea plane, on an `ocean` base |
| `a-pool-of-two-walk-planes` | `DW0886` | `validate` | seating a pool whose members declare two different walk planes on the base that derives an origin from it |
| `a-program-asking-for-a-seam-the-whole-does-not-hand` | `DW0882` | `detail` | declaring a `handed/` parameter for a seam the allocation does not hand |
| `a-program-that-marks-no-place-to-stand` | `DW0845` | `detail` | removing the program's one `mark`, so nothing answers the anchor the quests bound to the place |
| `a-program-whose-arch-misses-its-seam` | `DW0844` | `detail` | carving the annex arch one cell along the wall from the seam the plan handed it |
| `a-reach-that-completes-from-the-floor-below` | `DW0881` | `build` | widening the loft's completion radius to 2, so it completes from the hall floor three courses below |
| `a-rim-one-radius-out-of-reach` | `DW0850` | `build` | narrowing the well's completion radius to 2, so no walked cell on the rim reaches it |
| `a-rocket-under-a-roof` | `DW0899` | `build` | firing a rocket at `anchor/exit`, under the hall's stone ceiling |
| `a-tiller-pulled-from-the-hall-floor` | `DW0932` | `build` | playing the ferry's cutscene before its carry, so a pull from the open hall floor puts the whole party down there and nobody crosses |
| `a-bolt-beside-the-arrival` | `DW0958` | `build` | striking a lightning bolt two cells from `anchor/arrival`, where every player first stands |
| `a-pose-on-a-body-with-no-skin` | `DW1101` | `validate` | asking a plain villager to crouch beside the skinned curator |
| `a-flag-set-three-times` | `DW1102` | `validate` | repeating a `set-flag` on a cadence only a move, a particle and a sound keep |
| `a-moth-hopped-through-the-rafters` | `DW1103` | `build` | raising the hall moth's hop to four blocks, through the block over it |
| `a-bolt-on-a-copper-tile` | `DW0959` | `build` | laying a waxed copper tile under the exit and striking a bolt on it, so the game would scrape copper along a random walk |
| `a-row-with-no-picture` | `DW0890` | `validate` | pointing a `design.json` row at a stem no file under `design/concept/` answers |
| `a-signal-the-floor-does-not-carry` | `DW0891` | `build` | declaring the east strip `shown_by` a cactus that stands in none of its cells |
| `a-sky-no-picture-shows` | `DW0890` | `validate` | moving the midnight row to `night`, leaving an hour the world reaches that no approved picture shows |
| `a-sky-that-restates-its-picture` | `DW0721` | `build` | stating on `hall-exterior` the `{"sun": "high"}`+`clear` sky of the very row it answers, in place of the sun just risen it states |
| `a-moon-named-under-the-noon-sun` | `DW0931` | `validate` | naming the moon's phase on the counter's `{"sun": "high"}` cut, where the moon stands at the nadir |
| `a-night-whose-moon-nobody-named` | `DW0931` | `validate` | deleting the phase from the world's new moon just risen, which the party sees from the first tick |
| `a-sky-with-two-bodies` | `DW0931` | `validate` | naming both the moon just risen and the sun setting as the world's one time |
| `a-phase-that-restates-the-world` | `DW0931` | `validate` | copying the world's `new-moon` onto the Curator's sunrise cut, which already keeps the world's moon |
| `a-ninth-phase` | `DW0100` | `validate` | naming the world's moon `blood-moon`, a phase the pinned game does not have |
| `a-walk-plane-the-void-still-owes` | `DW0886` | `validate` | seating the shard, which declares no walk plane, on a `void` horizon |
| `nothing-places-the-whole` | `DW0883` | `validate` | deleting the entry box's pinned `min`, so nothing places the site plan |
| `two-presses-on-one-cell` | `DW0878` | `build` | hanging an `interact` objective and a click trigger on one anchor |
| `a-gate-the-path-already-cleared` | `DW0879` | `validate` | clearing a counter between the beat that fills it and the gate that reads it |
| `a-latch-no-press-sets` | `DW1080` | `build` | gating the third valve's `flag/valves-turned` on a round of 7, which no order of presses reaches, while the counter reads the flag |
| `two-bodies-on-one-mark` | `DW0896` | `build` | taking the page's offset away, so it is summoned onto the usher's own cell while the usher is still standing on it |
| `an-offset-out-of-the-room` | `DW0897` | `build` | writing the page's offset from the usher as forty cells instead of four, past the hall's east wall |
| `a-chestplate-on-a-horse` | `DW0898` | `validate` | putting a chestplate on the barded horse, which the server stores and the client never draws |
| `a-chest-that-is-not-there` | `DW0917` | `build` | hanging the trapped-chest trap on open floor, so the chest the party should open is empty air |
| `a-kill-nobody-can-be-credited-with` | `DW0913` | `validate` | paying for the kill of the usher, who is never unleashed and not `vulnerable`, so no player can ever be credited with killing him |
| `every-kill-on-a-fight-that-never-comes-back` | `DW0914` | `validate` | saying the bay's lone skeleton pays `every-kill`, when nothing ever seats it twice |
| `a-fight-that-comes-back-with-no-judgement` | `DW0915` | `validate` | removing `fires` from the muster's bundle, when every rest brings the muster back |
| `a-second-purse-on-the-one-sidebar` | `DW0919` | `validate` | asking the relics to stand on the sidebar beside the bounty, when the slot holds one objective |
| `an-archer-seated-beside-the-burning-corner` | `DW0922` | `build` | summoning the edge skeleton around the east bay, so its ring stands it in the near hall within its pursuit of the burning corner in the barrier pocket |
| `a-hatch-the-party-leaves-open` | `DW0923` | `build` | seating the muster at the hearth beside the terrace and laying a trapdoor shut over the west well: a player can open it and leave it open, and the muster then falls in |
| `a-question-no-act-asks` | `DW1198` | `validate` | taking `confirm` off the reliquary's lid, the one act that asks its question |
| `a-question-before-a-next-page` | `DW1199` | `validate` | making the Curator's first option, which opens his next page, ask the party first |
| `a-strongbox-beside-the-hatch` | `DW1047` | `build` | sinking two trapped chests in the near hall's floor beside the site-plan point's shaft hatch: opening a chest powers the closed iron trapdoor, which opens with no beat while the story still holds it shut |
| `a-sky-the-sun-does-not-obey` | `DW0928` | `validate` | holding the hall's sun in place: the overworld's day timeline overrides `visual/sun_angle` every tick, so the line would ship and do nothing |
| `an-attribute-the-game-never-heard-of` | `DW0928` | `validate` | spelling `visual/sky_colour`, which the pinned game does not register — the refusal names `visual/sky_color` |
| `a-colour-that-is-a-number` | `DW0928` | `validate` | writing the hall's sky colour as an integer where vanilla's data writes `#rrggbb` |
| `a-snow-at-summer-heat` | `DW0930` | `validate` | declaring snow in a climate at temperature 0.8, where vanilla rains |
| `an-atmosphere-nobody-stands-in` | `DW0930` | `validate` | declaring a third sky no place carries and no beat paints |
| `a-repaint-past-the-edge-of-the-world` | `DW0929` | `build` | widening the vantage's repaint four hundred blocks past every placed piece, into chunks nothing loads |
| `a-repaint-that-names-both-a-box-and-a-place` | `DW0929` | `validate` | giving the vantage's repaint both an anchor-centred region and a whole place |
| `a-landing-in-the-wall` | `DW0947` | `build` | moving the long gallery's landing two bays past its slab, so the view out of it runs through the end room's far wall into open air |
| `a-lamp-missing-from-one-bay` | `DW0946` | `build` | swapping the lantern in the bay the loop lands a body in for a soul lantern, so that bay is a different block and a different light from the one behind it |
| `a-light-round-the-corner` | `DW0946` | `build` | standing a lantern in the sealed cavity behind one bay's window, where no eye sees it but its light reaches one bay and not the next |
| `a-slab-too-thin-to-catch-a-fall` | `DW0945` | `build` | turning the loop on its side: a slab one cell thick in y under a drop, which a falling body passes between two polls |
| `a-crossing-that-moves-you-twice` | `DW0945` | `build` | drawing the slab seven courses thick while the landing stays one bay back, so a moved body is still in the slab and is moved again |
| `a-release-one-player-holds` | `DW0949` | `validate` | declaring the count the long gallery's release reads `player`-scoped, so one player is released and another still looped |
| `a-figure-in-the-hall` | `DW0948` | `build` | posting the hall moth in a bay of the long gallery, a body with an identity the move cannot repeat |
| `a-hall-nobody-releases` | `DW0311` | `build` | raising the count the long gallery waits for from 1 to 99, so the forced path never releases the loop and the route across its slab never opens |
| `a-floor-that-wakes-underfoot` | `DW0891` | `build` | raising the lidded pit's volume onto the lid, so the floor a body stands on before the beat is killed under it when the beat lands — the fourth shape, named in the configuration before the flip |
| `a-way-onward-through-a-pit-that-woke` | `DW0891` | `build` | moving the lidded pit's volume onto the counter the party walks to after the beat; its keep-out catches floor walked before the beat, so the visibility proof refuses it before the route proof would (`DW0510`) |
| `a-stage-with-no-term` | `DW0953` | `validate` | emptying the lidded pit's `when` to `{}` — a stage with no term |
| `a-stage-one-player-holds` | `DW0953` | `validate` | staging the lidded pit on the tokens, a datum each player holds for themselves |
| `a-wait-longer-than-two-minutes` | `DW0925` | `validate` | making a fallen player wait 121 seconds before rejoining, one past the two minutes a wait may last |
| `a-ladder-with-nothing-behind-it` | `DW0991` | `build` | turning the cabin ladder's four rungs to face into the cabin's wall, so each hangs on the open hall behind it |
| `a-shrieker-that-can-summon` | `DW0998` | `validate` | refilling the listening floor's shrieker with `can_summon=true`, a warden no wave declares |
| `a-sensor-caught-mid-click` | `DW0999` | `validate` | refilling the listening floor's sensor with `sculk_sensor_phase=active`, a click nobody made |
| `an-iron-door-beside-a-sensor` | `DW1047` | `build` | setting an iron door into the floor beside the listening floor's sensor, a door every footstep would open |
| `a-lever-beside-a-door` | `DW1047` | `build` | standing an oak door on the near hall's floor with a lever beside it: thrown, the lever opens the door with no trigger declaring it |
| `a-lever-over-a-dispenser` | `DW1047` | `build` | hanging a lever on the far hall's south wall two courses over the march's dispenser: its power reaches the cell above the dispenser, which the dispenser reads, and not the dispenser itself |
| `a-dust-line-laid-lit` | `DW1047` | `build` | laying the middle cell of the near hall's dust line at power 15: a relay not at rest is an origin, and the dust beside it reads it |
| `a-trap-that-dispenses-lava` | `DW1165` | `validate` | loading the plate's dispenser with a lava bucket, an item the dispenser does not shoot and the engine has no command form for |
| `a-dispenser-facing-a-wall` | `DW1166` | `build` | walling up the cell the march's dispenser faces, so the shot the plate's trap declares cannot happen |
| `a-dispense-with-no-dispenser` | `DW1167` | `build` | giving the strongbox's trapped chest a dispense effect on an anchor that names no dispenser socket |
| `a-catalyst-over-the-floor` | `DW1001` | `build` | setting a sculk catalyst into the near hall's floor, under a cell the party walks |
| `a-watcher-for-a-class-nobody-plays` | `DW0996` | `validate` | setting the Warden to watch the nearest `class/pilgrim`, a class stage 3 does not declare |
| `a-watcher-nobody-can-reach` | `DW0997` | `build` | setting the destrier at the annex threshold to watch within one block, where no cell the party walks to stands |
| `a-beat-with-no-interval` | `DW0993` | `validate` | setting the slow heartbeat to beat `every: 0` ticks, the same tick again forever |
| `a-chest-boat-with-a-rider` | `DW1096` | `validate` | declaring the hall's cart as an oak chest boat, whose second seat is its chest |
| `a-llama-under-a-saddle` | `DW1096` | `validate` | declaring the race pig as a llama, which the game does not steer under a rider |
| `a-boat-on-the-floor` | `DW1097` | `build` | seating an oak boat on the end room's dry floor |
| `a-floor-as-loud-as-the-source` | `DW0993` | `validate` | setting the slow heartbeat's `floor` to 1.0, the farthest ear as loud as the source, a reach without end |
| `a-beat-one-player-hears` | `DW0993` | `validate` | gating the slow heartbeat on the tokens, a datum each player holds for themselves |
| `a-beat-heard-both-here-and-there` | `DW0929` | `validate` | giving the annex drip, heard in a `region`, a `place` as well |
| `a-beat-in-solid-rock` | `DW0994` | `build` | moving the annex drip's box into the stone canopy over the hall's east bay, where no body can stand |
| `a-beat-the-game-never-heard` | `DW0326` | `validate` | misspelling the slow heartbeat's sound `entity.warden.heartbeats`, an id the pinned game does not hold |
| `a-lever-hung-on-a-pane` | `DW1002` | `build` | hanging a lever on the north side of a glass pane under the near hall's roof: a pane's side is not the full face a wall-hung block asks for, so the server drops the lever |
| `gravel-left-over-air` | `DW1002` | `build` | writing a block of gravel three blocks over the near hall's floor: the cell under it is air when the world build has run, so the server lets it fall, and a write landing under a falling block turns it into an item |
| `a-trap-that-takes-the-case-button-floor` | `DW1002` | `build` | having the plate trap's payload clear the pedestal column the case's button stands on: a beat nobody has to play, and the fill clears the pedestal before the button, so the server drops it |
| `one-branch-takes-the-case-button-floor` | `DW1002` | `build` | having `obj/take-the-bone` clear the same column only once `flag/skipped-the-label` holds: a write only one branch makes, judged as every write is |
| `a-copyist-in-the-open` | `DW1025` | `build` | standing the copyist, who declares `watch: "none"`, one block off the north wall, so seven of the cells a player can talk to her from lie behind her — though no step of the route talks to her |
| `a-statue-that-takes-blows-in-silence` | `DW1055` | `build` | taking the lines away from the iron sentry on the speaking row (and their two Chinese rows with them): a zombie in iron, not `vulnerable`, never unleashed, that a player can strike from the row and that says nothing |
| `a-line-on-a-body-that-bleeds` | `DW1056` | `validate` | giving the vulnerable sergeant a `struck` line: a box on a body that takes blows would take every blow meant for the fight |
| `a-touch-that-already-talks` | `DW1056` | `validate` | giving the curator a `touched` line: her right-click is her dialogue |
| `a-name-two-bodies-wear-at-once` | `DW1026` | `validate` | giving the factor the curator's name, so two bodies of one character stand in the hall from world init |

**A probe is the primary plus one declared edit.** It carries no copy of any
document the primary already holds; what it perturbs is written out in its own
`probe.json`, as a `patch` of JSON-pointer edits over the primary's canonical
form — so `peaceful-difficulty` is three lines:

```json
"patch": [
  { "doc": "world.json", "op": "replace", "path": "/content/difficulty", "value": "peaceful" }
]
```

The edits are `add`, `remove` and `replace`, applied in order by
`tools/ci/gallery_domain.py` while it materialises the point. Everything the probe
does not name comes from the primary on every run, which is what makes a probe
unable to drift from the campaign it perturbs. An edit whose pointer the primary
no longer has is a red naming the probe and the pointer, rather than a probe
quietly changing what it is about; `add` and `replace` are separate verbs so
that a key the primary GAINS is that same red rather than a silent overwrite.

A probe may ship a whole document, and several do: `site-plan.json`,
`detail-plan.json` and a `programs/` directory are documents
the primary cannot carry at all — `DW0839` refuses a campaign holding both `areas[]` and a site plan — so
there is nothing for them to be a copy of. A file that shadows a primary
document is refused. A probe may instead declare its edit against an
**overlay's** document, naming it by its path (`overlays/site-plan/site-plan.json`):
that document is brought into the point as the campaign's own and the edit is
applied to it, so the probe is the primary plus that document plus one edit and
ships no copy — a probe that both names an overlay document and ships a file of
the same name is refused.

A probe is an OVERLAY, not a campaign, so `delvec validate` pointed at a probe
directory refuses the directory (`DW0874`) rather than the document. Materialise
it over the primary first, exactly as the coverage gate does, and then run any of
them yourself:

```
python3 -c "import sys, pathlib; sys.path.insert(0, 'tools/ci'); import gallery_domain; \
  gallery_domain.materialise(pathlib.Path('probe-src'), pathlib.Path('gallery/probes/peaceful-difficulty'))"
target/release/delvec validate probe-src --prefabs gallery-prefabs
```

It exits 1, and the diagnostic it exits with is the one the probe's `probe.json`
names. For a probe the table marks `build`, run `delvec build probe-src -o out`
instead: `validate` accepts it, because what it declares is only wrong once the
anchors are resolved to cells.

They are not documentation of the refusals. They **are** the refusals: the
coverage gate runs each one and fails if the compiler ever starts accepting it,
because an exemption whose proof stopped holding is no longer an exemption.

## Building it

The piece, the mannequin skins and the texture images are generated by the engine's own generator, so
the whole thing builds from this repository alone — no content checkout:

```
mkdir -p gallery-prefabs
cargo run --release --manifest-path gallery/prefab-generator/Cargo.toml \
  -- gallery-prefabs --skins gallery/skins --design gallery/design --textures gallery/textures \
  --terrain gallery/overlays/site-plan/terrain
cargo build --release -p delvec --bin delvec
target/release/delvec build gallery -o gallery-out --prefabs gallery-prefabs
```

Then the three gates:

```
python3 tools/ci/check-gallery-coverage.py --prefabs gallery-prefabs \
  --build-out gallery-out --index gallery-coverage.md
python3 tools/ci/check-gallery-render.py --prefabs gallery-prefabs \
  --build-out gallery-out --frames gallery-frames
python3 tools/ci/gallery-baseline.py --prefabs gallery-prefabs
```

The last one builds the domain twice — this tree, and the commit it branched
from (`merge-base(origin/main, HEAD)`) checked out under `.gallery-baseline/`
and built there from its own sources — and prints the delta between them; its
report lands in `.gallery-baseline/report/`.

`gallery-coverage.md` is the map from every declared surface to the place the
gallery writes it — and, for anything written nowhere, the word **nowhere**.
`gallery-frames/` is one picture per declared view, for eyes; no pixel is
committed or compared, because a renderer's bytes are not the same across
drivers and the manifests beside the frames are what a machine reads.

The suite the gallery generates runs on a real server as part of the `tier 2`
job — it is by far the largest any campaign here emits, because a template is
emitted per surface that has one.

## Adding to it

When a change lands something a campaign author can write, the same change adds
its element here. The coverage gate reds until it does, and it reds only then: a
change that adds no authoring surface leaves the unit set alone and cannot fire
it. The discharge is usually one field line.

Two rules keep it usable. **Keep it legible** — an element that binds a surface
and tells a reader nothing has failed half its job, so name things for their role
and put the explanation in `note`. And **keep it singular**: a second gallery is
two authorities on one question, and is refused in review. A setting that cannot
coexist with the primary becomes an overlay under `overlays/`, declaring exactly
what it reaches.

An overlay that is a different campaign inherits the primary's `content/` file by file, and a function that names a place its world does not hold cannot resolve there: its `overlay.json` names each such part in `content_drops` (a file or a directory under `content/`, which `tools/ci/gallery_domain.py` leaves out and refuses when the primary holds nothing there). The four such overlays drop `function/works`, `function/cistern` and `function/hazard`, which write the long hall's works and cistern and the near hall's east pit.

An overlay that is the primary with a setting changed states only what it changes: its `overlay.json` says `"l10n": "delta"`, and each sidecar under its `l10n/` holds just the entries it changes over the primary's (`tools/ci/gallery_domain.py` lays it over the primary's, key by key, so a key the primary gains reaches the overlay with no edit; an entry equal to the primary's is refused). An overlay that is a different campaign, with its own cast and quest layer, states its sidecars whole.

## The annex, and what a socket is worth looking at

`area/annex` is a three-tile chain assembled from `pool/gallery-annex`. It is
what binds the piece verbs — `insert-piece`, `swap-piece`, `remove-piece`,
`reseed-piece`, `rewire-socket` and `fragment` — none of which any campaign or
fixture in this repository had ever written.

Three facts about it are worth stating, because each was a place a camera came
back with nothing:

**An unmated socket is a wall, not a hole.** `solver::seal_layout` fills every
unmated connector's opening with `minecraft:stone_bricks` and clears it to air
only when the socket mates, so the 3 × 3 opening a tile carves exists in the
world exactly when something is on the other side of it. A tile can therefore
carry both an anchor and a spare socket: reachable floor beside a sealed socket
borders a wall. That is what lets every tile declare the anchor its views frame
while the chain still keeps the spare socket `insert-piece` hangs a tile off.

**`rewire-socket open` is only writable where the far side is not the void.**
The verb clears an *unmated* socket's seal — a mated one is already an open
passage and is refused as a no-op — so the cell one step past the opening lies
outside every placed tile. In a world with nothing outside, that is a bottomless
column and `DW0322` refuses it, correctly: a way out onto nothing is a fall
nobody survives. Nor can the campaign lay ground there, because every massing
batch precedes every detailing batch (`DW0162`), so the opened socket already
exists when the world the batches leave is judged. The one unmated socket
whose far side is *not* the void is the one a `rewire-socket sealed` just
severed, because the partner's own plane stays walled — which is what
`batch/annex-seal-a-way` and `batch/annex-open-a-way` do, in that order: a
doorway bricked up on the far side and open on the near one.

**The chain is what binds the piece-mating check.** A socket is one of the two
places a prefab document says what a side of it is — the other is
`spatial_contract.faces`, which the hall carries and no annex tile does — and
`DW0780` reads both, so the chain's three tiles, mated end to end with four
socket faces meeting across two seams, are examined rather than passed over. The
build's binding line states it on every run, and the count is a fraction of the
placement rather than of the declarations, so a world whose pieces stop touching
reads as a zero rather than as a silence. What no campaign document here can
reach is a `DW0780` refusal itself: areas stand `AREA_SPACING` apart and the
solver computes every seated position, so an authored document has no surface on
which to move a piece off its seam. The refusal is a self-check over the solver's
own layout, and its perturbations live in `crates/delvec/tests/it/face_contract.rs`
— a mated piece detached by one block, and a pair that touches and declares
nothing across the plane it touches on.

**A tile carved from one material renders as one material.** Each tile wears a
`stone_bricks` panel around its socket openings and a `stone_bricks` floor under
its stone walls, because a seam camera aimed down a corridor of nothing but
`minecraft:stone` came back a rectangle of ONE distinct colour — which the render
arm reports, correctly, as a frame that shows no scene at all. The panel also
means a sealed socket reads as a bricked-up doorway rather than as a patch of the
wrong wall, the seal material being the same brick.

**The pool repeats a variant, and says so.** With two connector variants and two
filler slots the draw may seat one of them twice, which makes every anchor that
prefab declares ambiguous — `DW0498`, advisory, in the expected-warnings ledger.
The alternative it names is more distinct variants, and that is a choice about
the pool rather than about the seed.

**And the annex says what it does NOT guarantee.** `area/annex` seats three
pieces of a four-member pool, and the layout is only ever obliged to seat one of
them: the `entry` member, at the area origin. Everything else arrives because
the campaign required an anchor that piece carries, or because the filler draw
picked it. So the annex guarantees exactly `anchor/annex-threshold` — one of the
four names its pieces declare between them — and `trigger/stand-in-the-second-bay`
deliberately hangs on `anchor/annex-second-bay`, which is not one of them.
`DW0889`, advisory, in the expected-warnings ledger, on every `validate`,
`analyze` and `build`.

Read the pair together, because they are about the same anchor and say different
things. `DW0498` needs the settled draw: `gallery-annex-cell-b` is seated twice,
so the name has two carriers and resolution takes the first. `DW0889` needs no
draw at all: nothing obliges the layout to seat that connector, so the name might
not have been in the world to begin with. The trigger is green on both counts —
the draw does seat it — which is exactly why neither code refuses. What they buy
is that a creator reading this campaign learns the constraint before spending a
build, and `delvec prefab anchors --pool pool/gallery-annex` states the same set
with no campaign at all.

**The seam cameras stand in open air.** `DW0724` refuses any render-plan
camera whose eye cell is occupied, over every shot kind the plan holds — seam and
interior as well as player-POV. A seam eye stands four blocks along the seal's
axis, one cell under the ceiling, on the tile's centre column, so a lantern hung
there would be a camera inside a block; the generator also asserts those cells
are clear on every run (`ANNEX_SEAM_EYE_CELLS`).

**A showcase picture is taken from as far off as it needs.** The camera
`far-off-the-hall` (`design/cameras.json`) stands out in the void about 370
blocks south of the hall, well past the 192 blocks the campaign's
`view_distance: 12` serves a player, and the build takes it: a showcase frame
draws every chunk its scene loads, and the served view distance (`DW0956`)
judges only what a player is promised — the plan's views, its sightlines and
its cutscene shots.

`the-sentinel-strikes`, in the same record, is a STAGED picture: its `stage`
places a swordsman mid-step, a zombie down, one half through a swing, someone
seated with a drink and an allay in the air, holds the sentinel at a tick of its
strike in place of the one the world holds there, and takes the air of
`atmosphere/frost-hall`. None of it is in the build: the datapack and the server
tree are the same bytes with the stage and without it. The probe
`a-swing-past-its-end` asks one of those bodies for more than a whole swing, and
`DW1197` refuses it.

## The broken flight, and what a way costs to declare

The far half of the hall carries a **mezzanine**: a solid dais three courses
tall, with a stair up to it whose two tread courses are not there. It is the
only floor in the piece a body cannot walk onto, and a campaign puts the treads
back:

```json
{ "type": "open-way", "piece": "prefab/gallery-hall", "way": "broken-flight" }
```

That is the whole effect. **There is no region on it, no block and no
direction** — all three come from the piece's own `spatial_contract`, so the
beat and the building cannot disagree about what a way is. What the campaign
decides is *when*: this one fires when the party takes the muster's bone, and
the objective that asks them to stand on the mezzanine comes after it.

Three things are worth reading, because each is a place the claim could have
been empty instead of proved.

**The severance is proved on the bytes that ship, not asserted.** A way is an
opt-out from "reachable as built", and stranding supplies severance for free —
so the generator runs its own walk over the blocks it is about to write, twice:
once as shipped and once with the tread cells filled. The mezzanine must be
unreachable in the first and reachable in the second, or nothing is written at
all. It prints both counts (`409 stance(s) reachable shut, 425 laid`), so a
claim that stopped binding says so rather than going quiet.

**The way lives on the traversal edge, not on the effect.** `broken-flight` is
a field of the `stair` edge from `far-hall` to `loft` in the piece's contract,
confined to that edge's own transit volume. An unconfined way region would be a
licence to write anything anywhere at delve time, which is why the generator
asserts the tread cells lie inside the flight's `via` box before it exports
them.

**The three gate fields are not decoration.** The effect carries
`requires_flags`, `forbids_flags` and `requires_state`, and all three reach the
emitted command:

```
execute if score #party dw.f_muster_cleared matches 1
        unless score #party dw.f_hall_sealed matches 1
        if score #party dw.s_labels_read matches 0.. run fill 19 65 22 20 65 22 minecraft:stone_bricks
```

Each is a condition that holds wherever this beat can fire — the flag the
objective itself required, the flag the quest sets only afterwards, a count
that starts at zero and never falls. A gate that could be false here would be a
gate the completability proof credits and the delve does not honour, because
forcedness is decided at the effect's ROOT and not by its conditions.

The build publishes the ledger at `validation/ways.json`: one way staged across
one piece of five, four cells behind it, opened by a forced beat at critical-path
step 19, and twenty-three required elements examined against it.

**The treads are tested where every walk onto the loft steps.** Taking the bone
also sets `flag/flight-relaid`, and `trigger/test-the-treads` — an `approach`
within 2 of `anchor/flight-head`, the mezzanine's south edge where the flight
comes out — sets `flag/treads-held` and says so on the actionbar.
`obj/climb-the-loft` reads that flag, so the critical path performs the trigger,
and `DW1044` judges it: every walk from the bone to the loft passes the head of
the flight, so the build prints `1 judged …, 1 entered by every walk` and writes
the same counts to `validation/threshold-gate.json`. At range 1 the build is
refused: a walk exists that never stands where the selector is sure to catch a
body, and the message names range 2 as the least range every walk enters. The coverage gate reds if that ledger ever judges no
trigger; the refusal side is `probes/a-threshold-the-party-walks-round`.

**No signal changes a block.** Every cell of the built world that may hold a
block reading a redstone signal is judged against every cell that may hold one
originating it (`DW1047`): the build prints `DW1047 binding: 21 cell(s) that
may hold a reader judged of 21 (1 reading above, 0 in a shut gate, 3 laid by a
write); 24 cell(s) that may hold a source examined — 16 a player's input sets,
3 relay(s) at rest and not origins, 5 other origin(s) (15 laid by a write); 0
pair(s) in reach, the nearest origin 3 block(s) from a reader`, counting the
quests' props and effects beside the world as placed and every block the world
holds while it is built, and writes the counts, every pair and every source
cell to `validation/signal.json`. Each arm of the rule stands in the primary.
The levers, buttons and target the triggers read and the plate the trap reads
are entries, each with no reader in its reach. The march's dispenser is the reader that reads the cell
above it. Three cells of dust at rest cross the near hall's floor against the
east wall, south of the counter: a relay at rest emits nothing, so the line is
a marking on a floor and its cells are the relays at rest. A redstone torch
stands in the corner between the barrier line and the counter with no reader in
its reach, a light. The five divider gates are iron bars, which read no signal;
their 30 cells are the shut-gate cells the ledger counts. The judged gate side
is the site-plan point: the shaft's hatch and the crawl's cover are closed iron
trapdoors, readers in a shut gate, and no origin stands where its power reaches
them. The refusal side is the probes: `a-lever-beside-a-door`,
`a-lever-over-a-dispenser` (reached only through the cell above),
`a-dust-line-laid-lit`, `an-iron-door-beside-a-sensor` and
`a-strongbox-beside-the-hatch`.

**A plate fires a dispenser with nothing between them.** `trap/plate` declares
`effect: {dispense: {item: minecraft:arrow, count: 1}}` on `anchor/march`, whose
`dispenser` socket is the dispenser set in the far hall's south wall, facing
north up the lane. Nothing joins it to the plate: the build loads it at setup
(`item replace block … container.0 with minecraft:arrow 1`), and the plate's
detector calls `trap_fire_plate`, which spends the round and summons the arrow
0.7 north of the dispenser's centre and 0.1 up, moving north at 1.1
(`trap_dispense_plate`), or clicks when the dispenser is empty. Three
perturbations hold it to what it declares
(`crates/delvec/tests/it/gallery_dispense.rs`): a count of 2 moves the line that
loads the dispenser; the dispenser turned to face up moves the shot's `Motion`
and position; the effect taken away takes `trap_dispense_plate` with it. The
refusals are `a-trap-that-dispenses-lava` (`DW1165`),
`a-dispenser-facing-a-wall` (`DW1166`) and `a-dispense-with-no-dispenser`
(`DW1167`).

## The barrier pocket

In the near hall's north-east corner is a pocket whose only way in is a
**full-cube course** set into a 1.5-tall wall line. A body walking there steps up
onto the course and down the far side — crossing a line the same line refuses to
let it walk through, which is exactly what `DW0453` names.

Three bodies walk it, and each declaration is *paid for* because it changes a
verdict rather than restating one:

| Body | Derived | Declared | What the declaration does |
| --- | --- | --- | --- |
| `npc/warden` | ground | `flier` | waives the advisory the crossing earns |
| `npc/marshal` | ground | `climber` | waives it likewise |
| `actor/rafter-spider` | **climber** | `ground` | **tightens** — binds a body back to the surmount rule its species would have been excused from |

The spider is the one worth reading twice. A declaration that restates the
species is refused (`DW0454`), so `ground` cannot be written on a ground mob —
but on a derived climber it is not a restatement, it is a claim the build holds
the body to. None of them carries a skin, because a skinned body is a mannequin
and a mannequin is derived ground.

The build publishes the ledger: three bodies, **three exercised**, two advisories
waived, one of each class.

**The control, and it is the half that makes the greens mean anything.** Change
the course from stone to air and it becomes an ordinary doorway: the crossing
earns no advisory, all three declarations change no verdict, and `DW0454` refuses
them by name. Reproduce it in one edit —
`gallery/world-edits.json` → `batch/lay-the-barrier` → `region/barrier-course`.

The pocket sits off the critical path on purpose.

## The still ones

Every NPC a player can talk to watches the nearest player within eight blocks unless it declares otherwise, so `npc/curator` and `npc/factor`, which declare nothing, watch by default (the build's `watch binding:` line counts them `by default`). Three bodies declare a watch (spec-0101). `npc/warden`, the gatekeeper standing on
`anchor/warden`, a plain villager body, turns to face the nearest player within
eight blocks (`watch: {who: "nearest", within: 8}`); `actor/standard-bearer`, the
skinned mannequin at `anchor/march`, turns only to a player of the warder's class
within six (`watch: {who: {class: "class/warder"}, within: 6}`). Between them they
write both body classes, both forms of `who`, the mob and the mannequin summon,
and the yield on both walk drivers: the Warden goes over the barrier line to
`anchor/pocket` and the bearer carries the colours up to `anchor/vantage`, and
while each walks, the walk owns its facing; on the tick after it arrives the
watch has it back. `npc/marshal` watches because the party talks to him: his
muster faces south and the route brings the party to him from the north, so
without `watch: {who: "nearest", within: 4}` the party would walk up to his back
(`DW1025`; the build's `approach binding:` line counts him as drawn by a watch).

One body declares that it never turns. `npc/copyist` stands at the north wall
(`anchor/usher` and `offset: [0, 0, -4]`), bent over her page, with
`watch: "none"`: she holds the usher's south facing, and because a body that
does not turn is judged from every cell a player can talk to it from, not only
from the route — and no step of the route talks to her — the build's
`held-facing binding (DW1025):` line reads 25 cells judged over her one stance,
none behind her: the wall is at her back. Taking the declaration away makes her
watch by default, and her body gains the watch tag and a line in `watch_tick`.

The build says what it proved on its `watch binding:` line — the watchers
declared, the walked cells they were judged over, how many are drawable,
refused and unobservable — and writes
`validation/watchers.json`, the cell each generated PackTest stands its dummy on:
the walked cell in reach whose bearing differs most from the body's home facing.
`watch_npc_warden` and `watch_actor_standard_bearer` turn the body by its
`watch_tick` and see it hold that facing once the dummy is out of reach — the
bearer's first sees the dummy draw nothing until it wears the class — and then
lift body and dummy above the build limit to see one real `tick` reach the watch:
the bearer's own cell is inside `trigger/glimpse-the-marshal`'s approach, whose
cutscene takes every player out of the watch.
`watch_yield_*` sees each walk take the watch and give it back. The bot asks the
server, at every waypoint within reach, whether each body faces it, and prints
`[watch] …` with what it reached.

The probes are the two ways a watch is refused:
`probes/a-watcher-for-a-class-nobody-plays` (`DW0996`) and
`probes/a-watcher-nobody-can-reach` (`DW0997`); and a body the party talks to
is refused for facing away by `probes/a-copyist-in-the-open` (a held facing,
from every cell) (`DW1025`). The route's walk to the marshal arrives side-on,
through the main gate in the west corner, so narrowing his watch to one class
leaves him facing 90° off the approach, which `DW1025` admits; the route has
no talk beat that a narrowed watch turns its back on.

## The sentry, and the copyist who is dry as vellum

A body the game calls a monster, that cannot be harmed and does not fight,
standing where the party walks, says what it is when it is struck (spec-0119).
`actor/hall-sentry` is a zombie in an iron helmet and chestplate set on the
speaking row between the usher and the page (`anchor/usher` and
`offset: [2, 0, 0]`), never `vulnerable` and never unleashed: it carries
`answers.struck` and `answers.touched`, and wears an answer box — a
`minecraft:interaction` enclosing its body, summoned with the puppet by
`spawn_actor_hall_sentry` and carrying the two answers' tags — so a blow and a
right-click on it are each dispatched as the player who pressed, by
`minecraft:player_hurt_entity` and `minecraft:player_interacted_with_entity`.
`npc/copyist` is a husk, so the same rule holds her to `answers.struck`, which
rides her dialogue hitbox; a right-click on her is her dialogue, so a
`touched` line there is refused (probe `a-touch-that-already-talks`). The
usher and the page are villagers: in reach, and owed nothing. The build says
what it read on its `body answers (DW1055):` line — 13 bodies, 4 of a kind the
game discards on peaceful, 2 inert, 2 in reach, 3 lines owed and 3 declared —
and writes `validation/body-answers.json`, one row per body; the generated
`v119_answer_box_hall_sentry` PackTest stands the box with the puppet and
watches it go before the twin stands.

## The hearth stone, struck and touched

One block answers a left-click and a right-click, each with its own beat.
The smooth stone slab at `anchor/hearth-stone` carries `trigger/strike-the-hearth`
(a `strike`, answered to the striker) and `trigger/warm-at-the-hearth` (a
`use`, narrated to the party), both naming the same `prop`. A slab is a block
the game reports no press of, so each press's click box stands in every state,
and the build summons ONE `minecraft:interaction` over it wearing both
triggers' tags: the left-click lands in its `attack` record and the right-click
in its `interaction` record, so neither press takes the other's. The press
proof says how many boxes are shared and by how many presses
(`validation/press-proof.json`, `shared_boxes`), and the generated
`shared_box_<cell>` PackTest writes each record on the one box and reads which
press fired. Two presses of one button on one box, or a bell under a strike's
box, are still two bodies and still refused (`DW0878`).

**Touched, the hearth calls the party home.** `trigger/warm-at-the-hearth`
also carries a `teleport` whose subject is the party (`"from": "party"`):
every member, wherever they stand, is put on the hearth floor one cell east of
the fire (`anchor/hearth` + `[1, 0, 0]`: the fire's own cell hurts, and a mark
there is `DW1141`), each on a cell of their own — the mark's, then its nearest neighbours a body walks to — so
the build fixes four seats there (`validation/teleport-gate.json`,
`party_seats`; a mark with fewer is `DW1141`). The generated
`party_teleport_<key>` PackTest stands two members 48 blocks either side of
the hearth and finds one on each of the first two seats after the press. No
path performs the touch, so no leg leans on it. The probe `a-party-called-into-the-fire`
aims the call at the fire's own cell and is refused (`DW1141`).

## The heartbeat, and the drip

Three sounds beat over places (spec-0102). Under the hearth, one cell below
`anchor/hearth`, a warden's heartbeat sounds over the whole near hall
(`place: area/hall`, `floor: 0.4`). `pulse/the-heart` beats every 30 ticks
from `obj/hear-the-curator`, which sets `flag/lid-fell`, until
`obj/board-the-ferry` sets `flag/boarded`; `pulse/the-heart-racing`, the same
sound from the same cell at `every: 14` and `pitch: 1.2`, beats from that flag
on — a quickening is a second pulse on one source with a disjoint gate. The
third, `pulse/the-drip`, is a dripstone drip in the annex's second bay, heard
in a `region` and ungated, so it beats from world load. Between them they
write every field: both spellings of where a pulse is heard, a gate and no
gate, a namespaced sound and a bare one, an offset mark and a plain one.

The build says what it derived on its `pulse binding:` line — the farthest
standing ear, the range and the volume each `floor` asks for, how many pulses
are live on the forced route, how many have a listening station — and writes
`validation/pulses.json`, each pulse's derived numbers and its stations. The
forced route never walks into the annex's second bay, so the drip has no
station: the build says so with the `DW0995` advisory, naming the bay's box,
and the bot reports it `not_heard: no station` — a beat the party need never
hear is a design, stated, never passed. PackTest drives each heartbeat's gate
open and sees its chain start (`pulse_the_heart`, `pulse_the_heart_racing`),
shuts it by one term and sees the chain stop (`…_shut`), and sees world setup
reach the drip (`pulse_the_drip`). The bot stands `2 · every + 10` ticks at the
slow heartbeat's listening station in the hall and at its silent station down
the long hall, and at the racing heartbeat's listening station on the ferry
deck, and prints `[pulse] …` with the beats it heard and
`pulse binding: H of N pulse(s) heard at a listening station, S silent at a
silent station`.

The probes are the ways a pulse is refused: `probes/a-beat-with-no-interval`,
`probes/a-floor-as-loud-as-the-source` and `probes/a-beat-one-player-hears`
(`DW0993`), `probes/a-beat-heard-both-here-and-there` (`DW0929`),
`probes/a-beat-in-solid-rock` (`DW0994`) and
`probes/a-beat-the-game-never-heard` (`DW0326`).

## The music each scene plays

Every biome a camera can stand in states its music (spec-0109): the three
atmospheres and the ground. The frost hall plays a spaced track that never
interrupts; the still air is a silence that fades whatever plays; the ground is
a silence that lets a playing track run out; and the reckoning, the frost
hall's sky with only its music changed, plays one disc that replaces whatever
plays and loops back to back. The story moves the music by repainting the
place: at `obj/answer-the-marshal` a `stop-sound music` cuts the frost hall's
track and a `set-atmosphere` paints the reckoning over the whole hall, so the
muster's flyover a step later hears the reckoning — and says so
(`hears: atmosphere/the-reckoning`); the build reads every 4-cell its camera
passes in the configuration the forced route reaches it in and confirms it. The
emeralds' wide shot, whose camera hangs in the void above the hall's sky, says
it hears the ground (`hears: null`) — and scores itself (spec-0109 §3.6): its
`music` names a single-file disc that replaces whatever plays and loops, so for
the shot's length every 4-cell its camera can be in wears a variant of the
ground carrying that disc, and when it ends every cell wears the ground again. The porch at the long hall's mouth cuts the
cave's ambient mood and the warden's heartbeat by name, and silences the
jukebox, weather, friendly-creature and voice categories, and the played sounds
carry their own categories — the anvil and the case in `block`, the warden
behind you in `hostile`, the wither's cry a `music` stinger, the hearth and the
drip in `ambient`, the stone step in `player`, the kill chime in `ui`, the
chest's close stated `master` — so every one of the eleven categories is
written.

The build says what it read on its `music binding:` line and writes
`validation/music.json`: each biome's music, the word for what a playing track
does when the camera enters (`replaces`, `plays-out`, `fades`,
`plays-out-at-gain`); each
cutscene's judged cells and verdict; each `stop-sound`'s biome where it fires
and what it cuts there; and for the scored wide shot its painted cells, its one
paint line, its variant (`gallery:music/<digest>/void`) and the way out at the
ground. PackTest runs the wide shot's real paint, restore, interrupt and restart
functions and reads every painted cell's biome after each
(`cutscene_music_<n>`).

The probes are the ways a scene's music is refused:
`probes/a-sky-that-leaves-the-music-to-the-game`,
`probes/a-ground-that-leaves-the-music-to-the-game`,
`probes/music-for-a-builder-nobody-is`,
`probes/a-ground-that-paints-its-own-sky`,
`probes/a-cutscene-scored-with-nothing`,
`probes/a-cutscene-scored-for-a-builder-nobody-is` and
`probes/a-cutscene-that-paints-its-own-sky` (`DW1031`),
`probes/a-cutscene-that-hears-the-wrong-place` (`DW1032`),
`probes/a-cutscene-that-hears-a-sky-nobody-declared` (`DW0112`),
`probes/a-sound-stopped-in-a-category-the-game-lacks` (`DW0100`) and
`probes/a-sound-stopped-that-the-game-never-heard` (`DW0326`).

## The ferry, and what a link is

In the far hall's west corner is a **sealed cabin**: three walls and a roof,
no door, no gap. The beat `obj/cross-the-strait` stands inside it, and the only
way in is the ferry. The party boards the deck
(`obj/board-the-ferry`, which sets `flag/boarded`) and pulls the tiller:

```json
{ "id": "trigger/ferry-tiller", "at": "anchor/ferry-tiller", "on": { "on": "use" },
  "once": false, "requires_flags": ["flag/boarded"],
  "effects": [{ "type": "sequence", "steps": [
    { "at_ticks": 23, "effects": [{ "type": "cutscene", "seconds": 1, "path": [ … ] }] },
    { "at_ticks": 22, "effects": [{ "type": "teleport",
        "from": { "anchor": "anchor/ferry-deck", "extent": [1, 1, 1] },
        "to": { "anchor": "anchor/ferry-landing" } }] } ] }] }
```

A `teleport` in a trigger declared `once: false` is a **link**: a carry the
route proof takes where a walk fails, because a straggler left on the deck can
pull the tiller again and follow. The build splices the pull into the path —
`critical-path.json` carries a `trigger` step with `stand` (the deck cell the
tiller is pulled from, inside the volume) and `transport` (the landing) — and
the `DW0311 binding:` line counts the leg as carried by a link. The hall's
other two teleports, on `obj/take-the-bone`'s completion and on `quest/far-hall`'s,
are **gathers**: whoever is in the box travels, once, and no proof leans on it.

The teleport fires first and the cutscene plays at the landing one tick
later. A cutscene's end puts every player on the cell the presser stood on, so
a carry under the open bracket is undone (`a-crossing-the-cutscene-undoes`),
and a carry after it takes everyone or no one — which is refused wherever the
trigger can be pulled from outside the volume, as this tiller can from the open
hall floor (`a-tiller-pulled-from-the-hall-floor`). The layout graph draws the crossing as a `carry` edge
from `node/exit` (the deck is its station) to `node/ferry-cabin` (the landing
is its station), gated on the same flag, and nothing else joins the two.

**The landing completes the beat.** The ferry sets the party down inside
`obj/cross-the-strait`'s completion volume, so the server completes it on
arrival, during the tiller's step. `critical-path.json` keeps the reach step and
marks it `completed_on_landing`: the bot walks nothing for it and asserts the
marker already came.

**And a second link takes the party back out.** A sealed room nothing leaves
would end every walk there — the bot's death loop starts where the path ends,
and no lethal volume is reachable from inside the cabin. So the ferryman's chest
carries `trigger/cabin-tiller`, `once: false`, whose teleport moves whoever
stands in the cabin onto the exit; `edge/ferry-back` draws it, one way, from the
cabin to `node/exit` (the exit anchor is its station). `obj/reach-the-end` is the
last beat and comes after the crossing, and the return lands inside its volume
too, so the final step of the path is a reach a landing completes — the shape
whose campaign marker is due at the carrying step. `validation/teleport-gate.json`
reads two links and two gathers.

Five probes show what the engine refuses about it:
`a-way-onward-that-fires-once` (the teleport on the cabin beat's own completion
— a gather, `DW0311` naming it and prescribing the link), `a-lever-outside-its-own-boat`
(the tiller moved onto the broken plank, out of the deck volume's block reach, so no cell inside it pulls the tiller, `DW0932`),
`a-tiller-pulled-from-the-hall-floor` (the cutscene moved before the carry, so the
carry takes everyone or no one and the tiller can be pulled from the open floor,
`DW0932`), `a-crossing-the-cutscene-undoes` (the teleport inside the cutscene,
`DW0933`) and `a-carry-the-graph-never-drew` (the edge removed, `DW0934`).

**Who is in the shot** (spec-0095). The ferry's crossing and the first muster
cutscene leave a stand-in for every player where they stood, wearing their own
skin and gear: the party is in its own cutscenes by default, and the ferry
spells the default out (`"party": "present"`). The second muster
cutscene, the parade shot style by style, declares `"party": "absent"`: the
scene is the muster's, and its functions are `cs_muster_3_2_12687a8f_absent`
with no stand-in line. `validation/stand-in-gate.json` reads five present and
one absent (`DW0971`).

## The long gallery

On the far hall's roof, up a stair at the hall's east end, is a corridor of three
identical bays, each with two staggered baffles that close the view inside the bay: `loop/long-gallery` (spec-0086). Its slab
crosses the gallery at bay 2's mouth and moves every body that crosses it one bay
back, so the gallery goes on. It holds once `hall-open` is set and until
`hall-sealed`, and at most until `state/gallery-crossings` passes 1: the first
crossing counts 1 and lights a second lamp in every bay and the end room at once (`on_cross`, keyed by
`when`), the second counts 2 and the gate shuts, and the same plane is floor.
`obj/walk-the-long-gallery` waits at the gallery's far end, so the critical path
carries a `loop` step that crosses twice.

The build publishes `validation/loop-gate.json`. Its row for this loop holds 24
eyes (the landing's standing eyes and the catch band, where a walking body is
when the poll finds it), a span of 325 cells, 155 visible cells, all of them in
the near field and compared as blocks and as light at two skies over 13
configurations, no far differences, and one exercise step. The eight probes above
whose names start with a landing, a lamp, a light, a slab, a crossing, a release,
a figure and a hall are each this gallery plus one edit, and each is refused by
the rule that edit breaks.

## The long hall

In an area of its own, `area/long-hall` (`prefab/gallery-long-hall`), stands one
straight hall of identical 6-block bays with no fog. A soul lantern and a pillar
pair mark every bay, and a glowstone lintel lights the exit into a room at the
far end. `loop/the-hall-that-runs-on` stands across one bay's mouth and returns
a crossing body one bay back, so the lit exit, 54 blocks past the slab, stays
where it was (spec-0090). The gallery's long gallery closes its view inside one
bay and sees no far field; this hall is where the far field binds. Past the near
field of a 6-block jump (10.6 blocks), its cells may differ from their images,
and the build measures how far the jump moves each one on screen against the
1.2852° threshold. The binding line states the count of far differences admitted
and the largest shift (0.7574°).

The route runs through it. `quest/long-hall` plays between the near hall and the
far one: completing the counter in the annex carries the party across to the
hall's porch (a crossing, one-way by construction), the porch sets the
checkpoint on arrival (`obj/arrive-at-the-porch`), the party runs the hall
until the loop has turned it back twice and reaches the lit room
(`obj/reach-the-hall-end`), and completing that carries it back to the gallery
hall's arrival, where `obj/back-in-the-hall` sets the hearth again. The layout graph draws both crossings as `carry` edges (`edge/long-hall-in`, `edge/long-hall-out`), which the crossing realises (`DW0934`). The loop is
exercised on the route, so its binding counts an exercise step. Each seat is
judged over the area the party can stand in while that seat holds: the stake
proof (`DW0525`) judges the porch over the hall and the hearth over the gallery
hall, and the no-stranding proof (`DW0315`) does not ask the hearth to reach the
hall the porch has already replaced it in.

Two probes show what the far field refuses: `an-exit-too-near-to-hide` (a wall
across the hall 36 blocks past the slab, so the hall ends in view too near for a
6-block jump to hide; `DW0947`, raised at the world-edits replay, which prints
its loop binding first) and `a-figure-down-the-long-hall` (the hall moth posted 16
blocks past the slab, past the near field but moved too far by the jump;
`DW0947`).

## The yard: five vehicles, and a ridden leg of every objective kind

Behind the long hall's end room is a yard where five vehicles live (spec-0135), and the last six objectives of `quest/long-hall` each declare their leg ridden on one — one of every objective kind, and an act done from the seat. `vehicle/yard-jenny`, a donkey, stands by the door; `obj/catch-the-hen` (a `kill`) rides her up the lane to the hen the hall's end loosed. `vehicle/race-pig`, a saddled pig named Clover, stands in the paddock, the paddock its `bounds`; its saddle is declared in `equipment` and its `movement_speed` in `attributes`, every class's kit carries a carrot on a stick, and `obj/ride-clover` (a `collect`) rides it to the paddock's edge on the way back to the hen's feather; the sluice lever's beat takes it away (`despawn-vehicle`) and ends its re-seat — not the feather's own, because a drop is picked up where the hen falls and the pig would be gone before it was ridden. `vehicle/yard-skiff`, an oak boat named The Gull, is moored on a basin four wide and seven long against the far wall; `obj/row-the-basin` (an `interact`) rows it down the basin and throws the sluice lever beyond the rim from the seat, and `obj/open-the-crate` (a `collect` off a barrel afloat in the basin's far corner, one block over the water) goes on in the same sitting and opens it from the boat (spec-0135 §5): the `ride` step that carries each `stays`, the second does not `board`, and the ride after it carries the party to the rim to walk on. The crate can drift off: `obj/open-the-crate` has 600 ticks from the moment the lever is thrown, and if they run out the crate is lost and the groom starts the race down the yard anyway (`on_expire`: a line and the `start-race` its completion fires). The build exports the world in which it lapses, and there the party waits the clock out in the boat's seat — the one lapse waited aboard. `vehicle/yard-mare`, a horse, stands in the stable; `obj/ask-the-groom` (a `talk-to`) rides her down the yard to the groom. `vehicle/hall-cart`, a minecart, rests on the first of twelve level rails, a stop at each end; `obj/ride-the-line` (a `reach-anchor`) rides it: the engine pushes it when a body sits down. Its end hands the party a water bucket and puts `actor/basin-salmon` in the basin's far-west shallows, an actor with an answer box, and `obj/bucket-a-salmon` (a gathered `collect` of a salmon bucket) is the critical path's use on a body: the box steps aside while the collect is open, and the bot walks to the rim and uses the bucket on the fish (spec-0150 §5, the one `collect` form that collapses). The party arriving on the porch seats the cart again (`seat-vehicle`). A vehicle nobody rides returns to its mark every 100 ticks, and each has its two PackTest templates, `vehicle_<id>_seated` and `vehicle_<id>_reseats`. `state/aboard-the-gull` counts the boat's riders and `trigger/the-gull-casts-off` speaks when the first boards. The bot makes every ride the path takes as the inputs of a `perform` step of the verb `ride` — `mount`, `go` aboard and, for a ride that leaves, `dismount` — and the gallery bot job holds the path to a boat, a minecart and a mount boarded and an act made from a seat (`tools/ci/check-gallery-performance.py --rides`). Probes show what the class refuses: `a-chest-boat-with-a-rider` and `a-llama-under-a-saddle` (`DW1096`), `a-boat-on-the-floor` and `a-cart-facing-across-its-rail` (`DW1097`), `a-boat-moored-outside-its-bounds` (`DW1099`), `a-ride-that-goes-nowhere` (`DW0311`) and `a-ride-on-no-vehicle` (`DW0112`).

Between the slip and the oars the basin takes a toll: `obj/lay-the-toll` is an `interact` over an **area** rather than one block — its `region` is `anchor/long-hall-near-rim` `± [2, 0, 0]`, the air over the basin's five near-rim stones, and a salmon laid anywhere along them (`requires_item`, `takes_item`) completes it. Nothing is placed: the build tiles the box with five invisible click boxes (`area_obj_lay_the_toll`, each `dw_area`), whose floor a hundredth under the rim's top face encloses it, so a click on any stone of the rim lands on the area and a click anywhere else lands on what is there. The build proves a stance in front of the rim clicks it (`area binding (DW1143):`), and the bot walks there and right-clicks a tile; `DW1013 binding:` counts the five tiles against the grid. Its three answers say why a use did nothing before the slip is fished, without a salmon in hand, and after.

Five of those legs are also a race's course (spec-0139), one for every objective kind, and a sixth race is run by an actor. Each race is a row of `races[]`: `race/up-the-lane` (the `kill`, on the donkey), `race/round-the-paddock` (the `collect`, on the pig: two checkpoints run for two laps, a `passed` line, and its finishers placed on `board/hall-race`), `race/down-the-basin` (the `interact`, in the boat: a checkpoint over water), `race/down-the-yard` (the `talk-to`, on the mare) and `race/along-the-line` (the `reach-anchor`, in the cart, whose course is its one run, its finish across the line's last rail and the anchor the reach is done at, `DW1144`). Each is started by a `start-race` in the beat before its objective, each objective declares it as `course`, and the exported `ride` step's `medium` passes every checkpoint in order — the paddock's twice. Each objective completes only once its race is over, which for a party of one is the moment its own count is full. `race/the-march` is the far hall's: the standard bearer is its one listed racer, walked `along` it by the `move-actor` that takes it to the vantage, with a grace of a hundred ticks after it finishes; the porch's beat ends it (`end-race`). Every race has its `race_<id>_in_order` PackTest and the paddock's its `race_<id>_skip`, and the build prints the `race binding` line. Probes show what the class refuses: `a-race-of-laps-round-one-checkpoint` (`DW1117`), `two-checkpoints-on-one-cell` (`DW1118`), `a-course-nobody-starts` (`DW1119`) and `a-course-that-ends-short-of-its-reach` (`DW1144`).

The long hall is also a mode (spec-0140). `mode/the-long-hall` keeps `quest/long-hall`, and the arrival on the porch enters it (`enter-mode`, the last line of that beat): from there until the cart's line is ridden, every other quest is held — the reliquary, in progress beside the hall, is not announced, is off the compass and the journal, and none of its tasks completes; the far hall's loft, were its clock running, would stand still. Nothing leaves the mode by a line: when `obj/ride-the-line` completes the quest, `complete_q_long_hall` starts the far hall and asks `mode_the_long_hall_settle`, which finds nothing the mode keeps in progress and leaves it. The `leave-mode` in the far hall's first beat (`obj/back-in-the-hall`) fires with the map already in no mode and does nothing — a `leave-mode` is the story's early way out. The build prints the `mode binding` line: one span on the exported path, entered at the porch's step and left at the line's, seven objective steps inside. Its two PackTests are `mode_the_long_hall_holds` (the near hall's first task told and completable before the entry, neither under the mode, both after the leaving; the porch's own completable throughout) and `mode_the_long_hall_clock` (the loft's 700 ticks started, the mode entered, 725 ticks waited with its 35 seconds unmoved and nothing expired, the mode left, 34 seconds showing 25 ticks on, the loft expired 680 ticks after that). Probes show what the class refuses: `a-mode-that-keeps-nothing` (`DW1122`), `a-kept-task-keyed-from-a-held-hall` (`DW1123`) and `a-mode-that-holds-the-next-step` (`DW1124`).

Three more bodies carry another (spec-0135 §13). `vehicle/usher-pig`, a saddled pig with its `movement_speed` tuned, seats `actor/hall-usher` (`rider`) on the usher's own mark: when the usher is spawned it is put aboard by `ride`, and a pig it sits seats nobody of the party; the probe `a-rider-that-hops` hops it, and the hop is refused (`DW1114`), because a teleport sets a rider down. `vehicle/piglets` stands one pig per player present when the party arrives on the porch (`count {base 1, per_player 1}`, `spacing`, seated `by-story` beside the cart); its PackTest `vehicle_piglets_party` seats it at each party size, and the probes `a-pig-per-player-at-load` and `a-row-of-pigs-with-no-step` are refused (`DW1115`). The muster's wave rides saddled pigs (`waves[].mobs[].mount`, dressed and its speed tuned): the wave's tag is on the riders alone. `board/hall-race` is shown on the porch and hidden when the basin is rowed: riding Clover places the player who rode and the groom; the march flagstone (`trigger/step-on-the-plate`, `audience: presser`) places each player who steps on it, in the order they step — the PackTest `board_hall_race_players` places two in turn and `board_hall_race_places` the groom; `a-crowd-on-the-board` and `a-nameless-racer` are refused (`DW1116`).

## The sleeper on the porch, and the walk beside it

When the party arrives on the long hall's porch (`obj/arrive-at-the-porch`), a warden digs up out of the porch floor two blocks behind them: `actor/the-sleeper`, declared `entrance: "native"` and `outrun: true` (spec-0132). It is never a puppet — no `spawn-actor` names it — so the porch beat's `unleash-actor` is its arrival, summoned at its own mark with the emerge memory beside the `dig_cooldown` in its one `Brain` key (`unleash_the_sleeper`), and for 133 ticks it hears nothing and takes no blow. The porch is its roaming ground and the hall its lane: the party runs south down the hall while it stands up, out of its hearing before it sniffs, and the hall end's beat (`obj/reach-the-hall-end`) vanishes it.

The exported path names it as the pursuer of the one step walked while it is loose — the loop step that runs the hall (`pursuers` on that step, format 6; the porch step fires the unleash and the hall-end step the despawn, so neither is walked beside it). The bot walks that step with nothing staged away and nothing healed, reads the warden through `actor_census_the_sleeper` once a second, and the `pursuit` ladder stage reds on a death, on the warden absent at a reading, and on no reading at all; how far the warden wanders is vanilla's and is stated, not judged; the run closes with its `[pursuit]` line. The sculk ear counts the warden as the campaign's own: the run fails on a warden standing at the end with no `dw_actor` tag, on any shriek no walk was predicted to set off, and on a darkness no declared warden can stand for — one with no warden in reach, or one that arrives with a shriek. Three probes show what the engine refuses about it (`a-zombie-that-digs-out`, `an-entrance-nothing-unleashes`, `a-puppet-for-a-body-that-digs-out`). The wither's entrance is not in the gallery — its blast in a shared hall would reach every other element — and is proven by the emission tests (`crates/delvec/tests/it/native_entrance.rs`) against `docs/reference/native-entrance.md`.

## The fight, and the floor it needs

The far hall carries the one mandatory encounter — the muster, billed `elite`.
The ladder reads its bodies against the declaration and then stages them away; it
grades no fight. What still has to hold is that the bodies the probe reads are
the wave's own, so three facts about where things stand are load-bearing rather
than decorative.

**A killing volume does not share a room with a fight.** A lethal volume emits
`@e[x=…,dx=…,…]`, and a selector takes any entity whose bounding box touches
the region — a spider is 1.4 blocks wide, so it is inside a box while its feet
are still 0.7 blocks outside it, and the cell immediately beside a volume is
fatal to anything standing at that cell's near edge. Distance does not answer
this, because a fight does not stay where it is staged: the ladder's own census
found a re-seated cohort spread 14.4 blocks from its anchor. So all three killing
volumes live in the NEAR hall, and the
muster forms up beyond the dividing wall, in the far hall the quest's beat
names — the Marshal's answer, so no body of it stands while the party walks to
her. The wall is the guarantee; the generator checks the sides, not a radius.

**The pits sit where nothing walks.** Each is four blocks clear of every anchor
and of every cell the piece's own bodies are teleported through on their way to
the pocket, and none touches a gate mouth.

**The muster keeps two cells of air on every side.** A wave takes the standable
cells NEAREST its anchor, and standable is judged for a body one cell wide, so
an anchor with a wall two cells off seats the 1.4-wide member of the stack
against that wall: the census then reads a mob below full health before the
fight has started, and re-seat fidelity reds on a wave nothing has touched.
Staged one cell from the mezzanine's corner, this wave came back `1 of 3` below
full on both scripted deaths; in the open middle of the hall it comes back
whole. The same two cells keep the fight out of the loft's own completion box,
which stands three courses up and one cell wide along the dais's west face —
a jump inside it finishes a later objective during this one.

**The patrol comes down the hall as the party leaves it.** A lane squad's
`follow_range` is its lane's `aggro_radius` verbatim — eight. Eight blocks of
perception in a hall fourteen deep covers the hall, so there is no line the
patrol can walk that the party's route stays clear of: moved to the back wall,
the crossbows stopped reaching the muster and killed the bot on its way to the
finale instead. A fight the campaign does not bill and does not require is
therefore armed by the hall's own closing beat rather than by the beat that
opens it, and the back wall is where it walks when it arrives. Both halves are
held: the arming is a beat, and the generator holds the geometry, because an
ordering is the half a later edit can undo without moving a coordinate.

The generator holds the geometry of all of it, on every run, and prints what it examined:

```
gallery-hall: muster clearance bound — 3 killing volume(s), all across the wall at z=15 from the muster: anchor/west-pit 20.62, anchor/lid-pit 15.65, anchor/east-pit 22.80 (floor 8.0 block(s))
gallery-hall: lane clearance bound — the patrol line passes `anchor/muster` at [15, 1, 29], 10.00 block(s) away (floor 10.0)
```

## The party falls, and a body larger than its kind

Once the muster is cleared, the whole party dead at the same time is an act of the story (`trigger/the-party-falls`, `"on": {"on": "wipe"}`, spec-0153): when the last of them is back on the hearth's checkpoint the hearth counts as never struck, every member reads that it has gone cold, and an ending reads that it did. A death with a companion still standing is an ordinary death. No critical path holds a wipe; the story worlds that need the fall perform it, and `world/6` is one.

The first of the muster is a **stray a quarter larger than its kind** (`attributes: {"scale": 1.25, "knockback_resistance": 0.5}`): the build seats it on a mark all three cells of its height are free at, and the bot reads both numbers off the living body as the muster forms up. Drop the scale from the spawn and the muster is refused.

Five probes hold the edges: a fall told to the one who fell (`DW0427`), a lever on a fall (`DW1052`), a body twenty times its size (`DW0100`), a stray too large for its mark (`DW0312`), and a seat for a villager, who has none (`DW1101`).

## The works, where the campaign's own commands write the world

Past the long hall's yard, through a fence gate in its far wall, is a room whose every changed block is written by the campaign's own functions (spec-0148) — no verb of the story touches it. What it shows is the engine reading those lines, so the build's `world-write binding:` line and `validation/world-writes.json` are where to look.

**The vault.** Three floor levers stand by the west wall, and a barred door stands in the far wall. Nothing joins any lever to the door: `condition/works-levers` reads the three blocks' own states — two thrown, the third left down — `trigger/works-levers` fires when it turns true, once the plate has been stood on (`flag/works-plate-stood`), and runs `works/open-vault`, whose one line fills the door's box with air. The path performs the trigger as an act: it throws the two levers, from where it stands, and the door is shut on the path before that act and the vault beyond it is reached after (`obj/enter-the-vault`). Take the line out and the vault is refused, naming the door (`probes/a-vault-with-no-line`); put it behind a test of the count's score and it is refused the same way, the message naming the function, the line and both remedies (`probes/a-bridge-laid-behind-a-score`).

**A plate that fires nothing.** `obj/stand-on-the-plate` waits on the stone plate in the middle of the floor; nothing reads its signal. Ask one body for both plates and it is `DW0850` (`probes/two-plates-for-one-body`); have a line set the first lever and the levers' clause is no longer the member's act (`probes/a-lever-written-by-a-function`, `DW1157`); set a lamp beside it and the lever would light it (`probes/a-lamp-written-beside-a-lever`, `DW1047`).

**Every form a line of blocks is read in.** `works/dress`, run once the party walks in, lays the fence gate open (a door laid open is a way), sets a flower pot and keeps it, paves the floor under it by an offset from a named point, lays a rug between two named corners, re-lays it by a filter, clones it, raises a glass case on its faces, lays a water source at the head of the trough — it runs down the trough, a derived frame — and lays sand two courses over the floor, which falls — another. Its last line sits behind a test the engine does not read, so it is bounded, never leaned on.

**A frame.** `works/scatter` sets a cobweb wherever the marker the works made stands — a place computed when it runs — and `frames[0]` declares that it lands in the glass case. Inside it every proof assumes the worst, and the build prints the frame as unproven.

**What the works make and hand.** `works/supply` gives arrows and a token, a burst of haste, and calls down a bolt in the vault's corner, each read as the story's own effect; it makes a marker born with its own tag (which `works/close` kills) and a boat in its walled pen, off the way — solid, so its pen is a frame. A slowing and a second bolt behind a test are bounded: the bolt is judged as striking at any time (`probes/a-bolt-beside-the-groom`, `DW0958`). `works/close` takes the token back, an item the story never names, and turns the party to face back out of the vault.

**A hazard the content deals.** The east pit is `dealt_by: content`: the engine tags whoever it catches, and `hazard/scorch`, which schedules itself, burns them by `execute as {{caught:lethal/east-pit}} run damage @s 4 minecraft:on_fire`. Take that line out and the volume harms nobody (`probes/a-hazard-nothing-harms-in`, `DW1175`). The works' boat pen, walled two high where nobody stands, is a second volume the content deals, and the harm in it is a striking body: `works/supply` makes an arrow inside it — in the long hall, which no walk joins to the hall's listening floor.

## The cistern, where the story moves water

Past the vault, through a doorway in the works' far wall and two steps up, is a room whose water the campaign's own lines raise and lower (spec-0148). Each line is plain and runs from a task's completion, so the engine dates it and every later step stands on it.

**The tide.** Between the landing and a ledge across the room lies a pit two courses deep and five cells long: from the landing or the dry pit no body reaches the ledge. `cistern/tide`, run when the party reaches the landing (`obj/enter-the-cistern`), fills the pit with water to the ledge's foot, and the party swims across and climbs out onto it (`obj/climb-to-the-ledge`), facing the low grate of the outfall across the ledge's far end (`anchor/cistern-outfall`). The leg's water is exported with it, so the bot swims it. Take the line out and the ledge is refused. The way in from the vault crosses a stone plate on the doorway's sill (`anchor/cistern-sill`): `trigger/step-on-the-sill` (`on: step`, open once the vault is entered) fires on the body in its cell — the engine's own detector, never the plate's signal — and the landing waits on it (`flag/cistern-sill-crossed`). Every walk in stands on the sill, so the flag is one no player can miss (`DW1044`); the works' own plate is read by its block state, this one by who stands on it. Before the swim the party lifts the lamp standing on the landing by its east wall (`trigger/lift-the-landing-lamp`, a `use` on a lantern the trigger's `prop` places at `anchor/cistern-lamp`), and the climb waits on it (`flag/landing-lamp-lifted`); once out on the ledge it reads the tide post by the same wall (`obj/read-the-tide-mark`, an `interact` on an oak sign at `anchor/cistern-tide-mark`). The game reports no use of a lantern or a sign, so the engine stands a click box over each, and the bot right-clicks the box.

**The flood and the drain.** The party crosses a dry trough one course under the floor to reach the landing (`obj/enter-the-cistern`); that completion runs `cistern/flood`, which fills the trough with water. The water runs into the low culvert beside it, roofed and open only to the trough: the engine derives where it flows, and from that step the culvert is wall and no floor. Once the party stands on the ledge, `cistern/drain` fills the trough with air; the flow it came from is gone, and the culvert is walked (`obj/walk-the-culvert`). Take the drain out and the culvert is refused; take the flood out too and the culvert is walked with no drain at all. The tide and the flood fire at one step, and the drain takes away only the flood: the engine dates a derived flow by the write it flows from, not by every write of its step, so the pit's water stands on and the culvert is walked.

**The ebb.** A basin sunk in the ledge's end (`anchor/cistern-basin`, a step down into it at `anchor/cistern-basin-step`) is full of water in the piece itself, before any line runs, and the water reaches the lid over its far half. Reading the tide post runs `cistern/ebb`, which fills both boxes with air. No source is left in them or beside them, so the engine reads every cell dry, and the party walks down and under the lid (`obj/stand-in-the-basin`), as the bot does. Take the lines out and the floor under the lid is refused, for it is under water. Take out only the second and it is refused as well: the sources left on the step flow back over the rest.

**A frame over a whole place.** In the `site-plan` overlay, `dais/drift` sets a cobweb at the feet of whoever stands on the dais, a place computed when it runs, and `frames[0]` declares that it lands anywhere in `node/dais` — a whole place, by its id, which nobody walks.

**A lily pad a member may hold.** In the same overlay, `dais/offer` hands a lily pad behind a test the engine does not read. A member holding one may set it on any water, so the engine derives the cell over every water cell as one a pad may stand in, from world load on: a wall to a walk and never floor (the build's `placed by a member` count). The party swims nowhere there, so the overlay builds. The same line in the primary is refused: the hall's pool is swum on the first leg, and a swimmer cannot surface under a pad (`probes/a-lily-pad-the-works-may-hand`, `DW0311`, naming the cell).

## What the bot performs, form by form

The compiler writes each step a verb makes by hand as the inputs a player's client sends (spec-0150 §5), and the build's `perform binding:` line counts every form of that table over the exported paths — the critical path and every world path — zeroes included. The gallery holds each form at least once, each where its room would have it:

| Form | Where |
| --- | --- |
| `interact:box` | the tide post on the cistern ledge (`obj/read-the-tide-mark`) |
| `trigger:use-box` | the lamp on the cistern landing (`trigger/lift-the-landing-lamp`) |
| `trigger:step` | the plate on the cistern's sill (`trigger/step-on-the-sill`) |
| `trigger:strike-npc` | the blow that tells the Warden (`trigger/skip-the-label`) |
| `trigger:use-item` | the spyglass raised on the cabin roof (`trigger/sight-the-exit`) |
| `expire:seat` | the floating crate's clock, waited out in the boat (`obj/open-the-crate`, its lapsed world) |

The other forms are the hall's walks, presses, shots, rides and conditions described above. Each element above is load-bearing: take it out — the flag off the task that waits on it, the sill's trigger with its flag (left alone, a plate every walk crosses that fires a flag nothing waits on is `DW0311`), the tide post's task, or the crate's limit — and its form's count on the `perform binding:` line falls to zero on every path.

## Why the jobs gate

The gallery's five jobs — pieces, coverage, views, baseline, bot — are each a required status check. `tools/ci/check-required-contexts.py`
holds the manifest and `ci.yml` in lockstep.
