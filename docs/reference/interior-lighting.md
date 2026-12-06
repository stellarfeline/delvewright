# Interior lighting

> The measurements behind §1, §2 and §4.1 are `docs/notes/interior-lighting-measurements.md`.
> §6.5 records what could not be researched, so those gaps are not read as absence of practice.

How an interior is lit in a Delvewright delve. Agent-facing. Current behaviour.

**Light is placed while the room is designed. The engine only checks it.** Where a lamp hangs
is part of what a room is — a watch post, a turning toward the cellar, a niche nobody lights any
more. When a brightness check fails the repair is to re-arrange the room or raise the density of
what is already there, never to run a pass over a lightless scene afterwards: an algorithm cannot
place light for atmosphere, only for coverage.

Every rule below is marked **[cited]** with its source or **[authored]** — derived here from the
engine's own measured behaviour, or reasoned from a cited rule without a source of its own.

## 1. What the engine checks

`DW0210` refuses a build that declares the `play-in-light` intent (every new campaign does; without it the finding is a row of the craft report) when a reachable walkable cell in an area measures below light **3**
under the darkest reachable `(time, weather)` sky, with no `lighting` and no `mitigation`
declaration. `DW0211` is its declared-relight sibling.

The reachable cells are the standing states of the reach graph from the area's anchors, and the
survey takes them only from a whole graph (`light::surveyed_region`): a closure whose work passed
its ceiling (`nav::Ceiling`, the world's own size: its rest cells times one node's launches)
stopped partway, and a survey over it would judge the part it reached and report it as the area.
That survey is refused, `DW1042`, as every other proof over a partial graph is: a partial survey
of a site reads fewer judged cells than the whole graph of the same cells holds, and says nothing.

The model is `crates/delvec/src/compiler/light.rs` — the **one** authority for emission, opacity and the
flood. `crates/delvec/src/admit`'s prefab probe and spec-0010's assembled gate both read it rather than
keeping a copy.

Three facts follow, and they decide how much light a room actually needs. **[authored]** —
measured at engine `86944766` by reading `effective_sky`, `DARK_THRESHOLD` and `flood`.

**Sky light reaches exactly two cells deep at night.** `effective_sky` returns **4** for every
night hour (`dusk`, `night`, `midnight`, `dawn`), and weather is ignored at that floor. The flood
seeds a passable cell whose column above is open at that value and decrements **1 per step**. So:

| cell | light | verdict |
|---|---:|---|
| open to the sky | 4 | passes |
| one step from open sky | 3 | passes — the test is `l < 3` |
| two steps from open sky | 2 | **fails** |

An open arcade at the top of a tower still measures dark in its middle. No opening, louvre or
oculus lights a room at night. In a night delve, interior light is **placed** or it does not exist.

**The gate is a minimum, not a coverage requirement.** Light falls 1 per step, so an emitter of
level `E` holds every cell within `E - 3` steps of shortest passable path at or above the bar:

| emission | holds light 3 out to |
|---:|---:|
| 15 | 12 steps |
| 14 | 11 steps |
| 10 | 7 steps |
| 7 | 4 steps |
| 5 | 2 steps |
| 3 | 0 — lights only its own cell |

One lantern covers a 25-block-diameter sphere. **Paving a floor with a glowing block is a
misreading of this gate**, not an implementation of it — the bar is cleared by sparse fixtures
placed where a person would have hung them.

**`DW0210` reports the whole build's dark set, and the distribution rather than one cell.** It is
one diagnostic for the build, listing every dark place worst first — each with its dark-cell count
out of the cells measured in it, and its dark cells grouped into contiguous regions (adjacency is
`nav::World::neighbors`, symmetrised, so a region is a run a body can walk without leaving the
dark), each region with its extent and its own darkest cell. Both lists are capped and say how
many entries and cells they dropped, so a count read off the message is either the whole figure or
states that it is not.

**The list is split by whose cells are dark**, because the remedy is. Cells the derivation wrote
are one paragraph, prescribing the campaign's own `lighting` surface. Cells inside a frame a
`detail-plan` row bound are another: the fixture pass never enters a bound frame (a bound place
lights itself), so no plan-level `lighting` reaches them, and that paragraph names the place, the
piece bound to it, and the darkest cell in the piece's own coordinates — where the author has to go
and hang something.

The same rule reaches the piece one stage earlier: `delvec prefab lighting` measures a piece whose
spatial contract declares every space `enclosed` under **no sky**, because such a piece will stand
inside a plan's box under the whole's roof and meets none. A piece declaring an `open` or
`open_top` space, or no contract at all, is measured standing in open air.

## 2. Where a lamp may physically go

Passability is one table, `delvewright_dsl::blockshape` (spec-0056; the module doc of
`crates/dsl/src/blockshape.rs`), read by the grammar walk
(`impl Voxels for VoxelModel` in `crates/delvec/src/grammar/nav.rs`), the prefab light probe
(`crates/delvec/src/admit/light.rs`, through `blockshape::passes_body`/`supports_body`) and the
compiler's occupancy model (`crates/delvec/src/compiler/assembled.rs`, through
`blockshape::collision_class`). It classifies a block state by its collision box
(`blockshape::collision_class` and `collision_top_16`): a torch, a carpet, a candle, a pressure plate or
a tuft of grass is **thin** — a body passes through its cell, and it is not a floor level; a full
cube or a partial floor (a bottom slab, a snow drift) is stood on; a fence or a wall is a tall
barrier a body neither passes nor stands on. The grammar walk adds one convention of its own: a
skull on a floor cell is passable (`is_floor_skull` in `crates/delvec/src/grammar/nav.rs`).

So a thin emitter on a floor does not sever a walk, and a full-cube emitter — glowstone, a sea
lantern, a froglight — is a wall or a floor like any other block. Where a lamp goes is a craft
decision, and the placements architecture uses keep it off the cells a body crosses:

| placement | how | what it keeps clear |
|---|---|---|
| **into the wall face** | replace one course of a masonry column with the lamp role, masonry above and below | the cell was solid and stays solid |
| **under the ceiling** | hanging lantern in the air course above head height | body needs its own cell and the one above; the ceiling course is neither |
| **in a niche** | recess cut into the wall, lamp inside it | the niche is not on the walk |
| **on a ledge, sill or shelf** | standing lantern on a solid block above floor level | the supporting block is not floor a body uses |

Architecture puts light in sconces, brackets, hanging chains and window recesses for its own
reasons.

## 3. The craft rules

### 3.1 Motivated light — every source has an in-fiction reason to be there **[cited]**

A *fixture* is the visible plausible cause; a *motivated* light is one that has one.

> "A **light fixture** is a visible plausible source of light, like a light bulb or a fireplace. …
> A **motivated light** is a light source with a plausible fixture." — The Level Design Book,
> [Lighting](https://book.leveldesignbook.com/process/lighting)

> "Motivated lighting is the technique used to imitate or accentuate existing light sources.
> Motivated light is commonly described as light within a shot that can be justified." —
> [StudioBinder](https://www.studiobinder.com/blog/what-is-motivated-lighting-in-film/)

**The contested half, and it is worth knowing.** Steve Theodore (Half-Life, Team Fortress,
Counter-Strike) argues the opposite emphasis:

> "Many games shy away from overtly theatrical lighting, fearing that players will wonder where
> that helpful little light is coming from. **Audiences rarely notice or care** … Light for the
> effect you need, and to hell with physics." — *Game Developer*, March 2005,
> [How and where to use colored light](https://www.gamedeveloper.com/design/lighting-design-fundamentals-how-and-where-to-use-colored-light)

His refinement is the usable rule, and it is stated nowhere else found: **strong lights need a
plausible source, soft fills do not.** In Minecraft the distinction mostly collapses, because
every emitter *is* its own visible fixture — there are no invisible fills except the `light`
block. That makes motivation cheap to honour here and is why this document keeps it. **[authored]**

### 3.2 A scene needs more than one role **[cited]**

> "(1) **Key light** is the main dominant light source … (2) **Fill light** brightens darker areas
> to avoid plunging everything into shadow. (3) **Rim light** highlights edges to pop the
> foreground from the background." — The Level Design Book,
> [Three point lighting](https://book.leveldesignbook.com/process/lighting/three-point)

Three-point is a camera theory and the player owns the camera:

> "the big problem with using three point for games is that it assumes you have complete control
> over the camera… but what if the player controls the camera?" — Robert Yang,
> [GDC 2018: How To Light A Level](https://www.blog.radiator.debacle.us/2018/03/gdc-2018-how-to-light-level-slides-and.html)

The book's recommended replacement is spatial rather than framed, and its first two strategies are
directly buildable in a delve:

> "⚀ 1. Focal point — Place a lone light source to emphasize a specific point or place, to suggest
> the player approach this exact location. ⚁ 2. Focal frame — Place two similar light sources next
> to each other to frame something in the space between… Frame an entrance or exit. Torches,
> sconces." — [D6 lighting](https://book.leveldesignbook.com/process/lighting/d6-lighting)
> (strategies 4–6 on that page are headings with no body text; do not cite them as elaborated)

### 3.3 Light and dark are a navigation grammar **[cited, with a documented dissent]**

> "**EXIT HIGHLIGHTING** — … the scene is mostly plainly lit, but the intensity of the exit-area
> draws the player in… **PATH HIGHLIGHTING** — … emphasizes the correct route through the area."
> — Magnar Jenssen,
> [Functional Lighting](https://www.worldofleveldesign.com/categories/wold-members-tutorials/magnar_jenssen/functional-lighting-magnar-jenssen.php)

Darkness is the negative half, and the hierarchy is the load-bearing part:

> "The far wall is dark, maybe it leads to a backdoor or a closet. It's probably not a primary
> exit, which would be lit more prominently." … "Build a hierarchy. Big important exits should
> have more important looking lighting, while secondary spaces should have dimmer less focused
> lights." — The Level Design Book, [Lighting](https://book.leveldesignbook.com/process/lighting)

> "Players are attracted to the light. God rays draw attention and a line to the goal." — David
> Shaver (Naughty Dog), *Invisible Intuition*, GDC 2018,
> [Director's Cut deck](http://davidshaver.net/DShaver_Invisible_Intuition_DirectorsCut.pdf)

**Three qualifications, and a design that ignores them will over-claim.**

- The same book that supplies the hierarchy rule **rejects the framing**: "We urge level designers
  to reject notions of 'guiding the player'"; and calls leading-line reasoning the "shot
  composition fallacy" — "A video game level is a place, not a painting, photo, or film"
  ([wayfinding](https://book.leveldesignbook.com/process/blockout/wayfinding),
  [composition](https://book.leveldesignbook.com/process/blockout/massing/composition)). It
  concedes this is a minority position. Shaver's deck, meanwhile, teaches leading lines as one of
  its principles — **the two best sources here disagree on exactly this point.**
- The same book's wayfinding table ranks "lighting, color" at **40% certainty**, *below*
  environmental storytelling, ground composition and repetition. Lighting is a suggestion, not an
  instruction.
- Lighting-as-guidance can hide a layout defect: "It's usually better to add breadcrumbs to your
  blockmesh after early playtests because they can hide fundamental layout guidance problems." —
  Shaver.

**Consequence for this engine [authored]:** light may reinforce a route the geometry already
makes legible. It may not be the only thing that makes a route legible.

### 3.4 Landmarks orient; light is not what makes them landmarks **[cited for the first clause, authored for the second]**

> "**Landmarks (aka weenies)** • Orients players. • Distant object seen from many vantage points in
> the level. • A goal to work toward." … "They also have unique silhouettes so you don't confuse
> them." — Shaver, GDC 2018

> "Landmarks become more easily identifiable … if they have a clear form; if they contrast with
> their background; and if there is some prominence of spatial location. Figure-background
> contrast seems to be the principal factor." — Kevin Lynch, *The Image of the City*, 1960

**No source found states "light the landmark so it reads as a beacon across the space" as a
principle.** The nearest attested things are the D6 focal point and Lynch's figure–background
contrast. So: a landmark earns recognition from its silhouette, and light may make that silhouette
legible at night — but treat the beacon reading as **authored**, not as established practice. This
matches the constitution's own rule that the silhouette carries the recognition detail cannot.

### 3.5 The eye reads contrast, not absolute brightness **[cited]**

This is the best-evidenced rule in the set and the one that resolves "make it dark" against a
minimum-brightness gate.

> "**The key-fill ratio is distinct from the overall brightness of the scene.** High ratio scenes
> are typically darker overall than those with lower ratios." … "our eyes are programmed to
> recalibrate their perceptions of light and dark… **we instinctively see contrast as a proxy for
> the intensity of light in a scene.**" — Steve Theodore, *Game Developer*, April 2005,
> [Using contrast in your game](https://www.gamedeveloper.com/art/lighting-design-fundamentals-using-contrast-in-your-game)

He gives a floor worth keeping: "begin experimenting with a moderate contrast ratio, in the region
of 3:1. Go much lower than that and it becomes difficult to perceive the 3D contours of a space".

And the industry convention for darkness:

> "game developers generally follow the film industry convention ('Hollywood Darkness'): **make it
> *feel* dark, but don't actually make it dark.**" … "If we light our level 'accurately' with
> pitch-black darkness, then players can't see where to go and become frustrated." — The Level
> Design Book, [Lighting for darkness](https://book.leveldesignbook.com/process/lighting/darkness)

On a night moodboard the same page notes: "it's actually pretty bright; what makes it feel dark is
increased contrast".

**Consequence for this engine [authored]:** a design record that calls a room "dark" is asking for
a *ratio*, not for light 0. A room whose lit pool sits at 12–15 and whose corners fall to 3 reads
as darker than a room flat at 7, and only the first passes `DW0210`. The gate and the atmosphere
are not in conflict; a flat, evenly-lit room is the thing both reject.

### 3.6 Colour temperature is an authored code, not a universal one **[cited]**

> "We all know the basics of color association: red for danger, blue for peace… It can be very
> tempting to fall back on these old standbys as a shortcut to an emotion. Often, though,
> dominating color schemes can backfire." — Theodore, March 2005

His *Half-Life 2* example is the proof that the code is learned:

> "**The opening levels of Half-Life 2 use the play of color temperature the opposite way: The
> player quickly learns to associate the warm colors of sunlight and open space with danger, while
> the blues and greens of murky sewers and tunnels become indicators of safety and concealment.**"

**Consequence for this engine [authored]:** Minecraft gives exactly one temperature axis that
costs nothing — the **soul** variants (soul lantern, soul torch, soul campfire, soul fire) are
cyan-white against the orange of every ordinary flame, and they are simultaneously *dimmer* (10
against 15). Warm-versus-cool and bright-versus-dim are therefore the same decision here, which is
a real constraint on how much a delve can say with colour. Consistency across a delve is what makes
either readable.

## 4. The emitter table

Emission values **mirror** `emission()` in `crates/delvec/src/compiler/light.rs`, which is the authority
and carries a per-block wiki citation for each entry. If this table and that function disagree,
the function is right. The other columns are what a designer needs and the engine does not model;
they are read from each block's own page on `minecraft.wiki`. **[cited]**

**"Modelled"** says whether `emission()` knows the block. A block it does not know emits **0** in
the proof, so it cannot clear `DW0210` however bright it is in game — see §4.1.

| emitter | light | modelled | full cube | waterloggable | attaches to |
|---|---:|:---:|:---:|:---:|---|
| [lantern](https://minecraft.wiki/w/Lantern) | 15 | yes | no | **yes** | top face of a block, or **hung** from a block or chain above (`hanging=`) |
| [soul lantern](https://minecraft.wiki/w/Soul_Lantern) | 10 | yes | no | **yes** | as lantern |
| [torch](https://minecraft.wiki/w/Torch) | 14 | yes | no | **no** — pops off in water | top of a solid block; `wall_torch` is a **separate id** with `facing` |
| [soul torch](https://minecraft.wiki/w/Soul_Torch) | 10 | yes | no | no | as torch |
| [campfire](https://minecraft.wiki/w/Campfire) | 15 | yes (`lit`) | no | **yes** (extinguishes it) | floor. **Damages anything in its cell**; any block above it prevents that |
| [soul campfire](https://minecraft.wiki/w/Soul_Campfire) | 10 | yes (`lit`) | no | yes | as campfire, double damage |
| [glowstone](https://minecraft.wiki/w/Glowstone) | 15 | yes | **yes** | no | ordinary block |
| [sea lantern](https://minecraft.wiki/w/Sea_Lantern) | 15 | yes | **yes** | no | ordinary block |
| [shroomlight](https://minecraft.wiki/w/Shroomlight) | 15 | yes | **yes** | no | ordinary block; passes redstone |
| [froglight](https://minecraft.wiki/w/Froglight) ×3 | 15 | yes | **yes** | no | ordinary block. No plain `froglight` id — only the three prefixed ones |
| [glow lichen](https://minecraft.wiki/w/Glow_Lichen) | 7 | yes | no | **yes** | **any face** of a solid block, several at once |
| [amethyst cluster](https://minecraft.wiki/w/Amethyst_Cluster) | 5 | yes | no | yes | a solid full surface; refuses fences, chains, lanterns, panes |
| large / medium / small bud | 4 / 2 / 1 | yes | no | yes | as cluster |
| [end rod](https://minecraft.wiki/w/End_Rod) | 14 | yes | no | no | **any face of any block**, and **survives its support being removed** |
| [magma block](https://minecraft.wiki/w/Magma_Block) | 3 | yes | **yes** | no | ordinary block. **Damages anything standing on it** unless sneaking |
| [crying obsidian](https://minecraft.wiki/w/Crying_Obsidian) | 10 | yes | **yes** | no | ordinary block |
| [jack o'lantern](https://minecraft.wiki/w/Jack_o%27Lantern) | 15 | yes | **yes** | no | ordinary; **lights while submerged** |
| [lit furnace / smoker / blast furnace](https://minecraft.wiki/w/Furnace) | 13 | yes (`lit`, default false) | yes | no | directional; only while active |
| [sea pickle](https://minecraft.wiki/w/Sea_Pickle) (1–4) | 6/9/12/15 | yes | no | always | **only lights underwater** |
| [cave vines + glow berries](https://minecraft.wiki/w/Glow_Berries) | 14 | yes (`berries`) | no | no | **hangs** from a block's bottom face |
| [light block](https://minecraft.wiki/w/Light_(block)) | 0–15 | yes (`level`) | invisible | yes | **attaches to nothing**; survives neighbours breaking |
| [beacon](https://minecraft.wiki/w/Beacon) | 15 | yes | no | no | lights **without** a pyramid or beam |
| [respawn anchor](https://minecraft.wiki/w/Respawn_Anchor) | 0/3/7/11/15 | yes (`charges`, default 0) | yes | no | **explodes if used outside the Nether** |
| [brown mushroom](https://minecraft.wiki/w/Brown_Mushroom) | 1 | yes | no | no | **emits nothing in a flower pot** |
| [enchanting table](https://minecraft.wiki/w/Enchanting_Table) / [ender chest](https://minecraft.wiki/w/Ender_Chest) | 7 | yes | no | ender chest yes | ordinary |
| [candle](https://minecraft.wiki/w/Candle) ×1–4 lit** | **3/6/9/12** | yes | no | yes | up to four per cell, on a **solid** block; placed unlit |
| [copper bulb](https://minecraft.wiki/w/Copper_Bulb)** | **15/12/8/4** by oxidation | yes | yes | no | ordinary; toggles on a redstone **pulse** |
| [copper lantern](https://minecraft.wiki/w/Copper_Lantern)** | **15** | yes | no | yes | as lantern. Added 1.21.9 |
| [copper torch](https://minecraft.wiki/w/Copper_Torch)** | **14** | yes | no | yes | as torch. Added 1.21.9 |
| [redstone lamp](https://minecraft.wiki/w/Redstone_Lamp) (lit)** | **15** in game | **0** (§4.1) | yes | no | ordinary; instant on, 0.2 s off |
| [sculk catalyst](https://minecraft.wiki/w/Sculk_Catalyst)** | **6** | yes | yes | no | ordinary |
| [firefly bush](https://minecraft.wiki/w/Firefly_Bush)** | **2** | yes | no | — | added 1.21.5 |

### 4.1 What the model measures, and the three it deliberately does not **[authored]**

`emission()` is measured against the pinned server jar itself: every value is what
`BlockState.getLightEmission()` returns over the whole blockstate registry — 1166 blocks,
29,671 blockstates, 109 of them emitting at some state. `emission_table.rs` asserts
`emission ≤ game` over all 29,671, so the never-overestimate contract is proven rather than
assumed, and a future version's new emitter reds here instead of silently costing a designer a
fixture.

Three ids sit deliberately **below** the game, and the rule is: evaluate the blockstate the world
ships with, except where the world re-derives the property at load, and there take the minimum
over the states the world can reach.

| id | modelled | why |
|---|---:|---|
| redstone lamp | 0 | no `onPlace`; the first neighbour update with no signal schedules an unlight, and assembly is such an update. A shipped lit lamp is not a stable configuration. |
| trial spawner | 0 | block-entity-owned; the minimum over its six states is 0 |
| vault | 6 | block-entity-owned, but every state is 6 or 12, so 6 holds whatever the entity does |

A copper bulb is **not** in that set: shipped lit in a room with no redstone, it stays lit.

> **A room lit only by candles builds.** So does one lit by copper lanterns, copper torches, a
> sculk catalyst or a firefly bush.

Candles are the fiction-correct low, warm, domestic source, and the proof sees them: `3/6/9/12`
by count, and **0 when unlit**, so a candle placed as decoration still costs nothing.

## 5. The mob-spawning floor

**At 1.21 a hostile Overworld mob needs `block light == 0` *and* internal sky light ≤ 7.**
**[cited]**

> "In the Overworld, if the **internal sky light** level is **7 or less** (which always occurs
> inside a cave) and the **block level is 0**, all Overworld monsters can spawn."
> — [Mob spawning](https://minecraft.wiki/w/Mob_spawning)

This changed in 1.18 and the change is the important part:

> "**1.18** (Experimental Snapshot 1): Block light level now must be **0** for many hostile mobs to
> spawn." — [Light § History](https://minecraft.wiki/w/Light)

**The floor on interior light is therefore block light 1, not 8. [authored]** Any enclosed room
has sky light 0, so block light is the only gate. `DW0210`'s threshold of 3 sits **above** the
spawn floor, so **a room that satisfies the darkness gate is already spawn-proof** — the two
constraints do not compete, and atmospheric darkness at block light 1–4 is mechanically safe.

Carve-outs a delve should know: **slime-chunk slimes ignore light entirely**; **blaze and
silverfish spawners need light 12**; and mobs cannot spawn on **bottom slabs, glass, trapdoors,
leaves, ice or rails at any light level**, which is usually cheaper than lighting.

**Hazard.** Most indexable community lighting advice predates 1.18 and states the old "light 8"
rule — including [minecraft101](https://minecraft101.net/t/lighting.html), whose torch-spacing
tables are built on it. Do not mine spacing figures from undated guides.

## 6. What established map-makers do

### 6.1 Hide the source, keep the light **[cited]**

The oldest and most consistent practice in the record is that the *fixture* is often concealed
while the light stays. From the Minecraft Forum
[hidden lighting](https://www.minecraftforum.net/forums/minecraft-java-edition/discussion/193082-hidden-lighting)
and [indoor lighting](https://www.minecraftforum.net/forums/minecraft-java-edition/survival-mode/218004-indoor-lighting)
threads:

> "Place a light source of any kind in a hole, then place carpet on top." — Outkin, 2014
> "You can cover torches with half slabs or stairs on floors and ceilings." — nocturn333, 2014
> "I hide jack-o-lanterns under water." — Vincenzo, 2011

and glowstone recessed "in the wall at the base of the windows" to wash light upward through
stained glass — cove lighting, in effect. The wiki's own
[Adding beauty to constructions](https://minecraft.wiki/w/Tutorial:Adding_beauty_to_constructions)
tutorial recommends "redstone lamps or sea lanterns and glowstone **instead of torches**", plus
chandeliers and a ceiling-hung beacon.

**Caution for this engine [authored]:** the covering block is classified by the shared collision
table like any other (§2) — a carpet is thin and not a floor level, a bottom slab is a partial
floor. Recessing the emitter into the wall or ceiling keeps it off the walk entirely.

### 6.2 The light block is the adventure-map tool **[cited]**

> "Maps are always cluttered with glowstone and torches. Why not have a only accessible in creative
> light source, that provides light without an eyesore." — Surfer_72, 2012,
> [invisible light source for map makers](https://www.minecraftforum.net/forums/minecraft-java-edition/suggestions/70064-invisible-light-source-for-map-makers)

Three facts decide whether a delve should use it, all from
[Light (block)](https://minecraft.wiki/w/Light_(block)):

1. **In Adventure mode it is completely invisible and inaccessible** — and a delve is Adventure
   mode. It is the only emitter with no visual presence at all.
2. It **attaches to nothing**; breaking a neighbour does not remove it.
3. **A falling block, or any block placed into its cell, destroys it** — silently.

**Use it only where an unmotivated fill is genuinely wanted [authored]**, and prefer a real
fixture everywhere else: this document's first rule is that light is part of what a room is, and
an invisible source is by construction not decoration.

### 6.3 "Gradient" means the palette, not the light — a correction **[cited]**

The brief for this research assumed builders discuss light-level gradients. They mostly do not.
In build-team vocabulary a gradient is a **block-value** gradient:

> "A gradient is simply a transition from one value and/or colour to another. In Minecraft this
> means transitioning one block to another to create a gradient effect on a surface."
> — [Conquest Reforged, Gradienting your Builds](https://www.conquestreforged.com/guides/gradients)

That page does not discuss light sources, lighting or shadow at all. The community's craft language
for "light and dark" lives in the **palette**. The clearest attributable statement of light used
for *contrast* rather than illumination is a build guide:

> "I set my light sources behind the build so it lights up the back of the build along with the
> wall behind it, making the build pop from its backdrop." — NutmegNam,
> [Building Tips From a #1 Builder](https://hypixel.net/threads/guide-building-tips-from-a-1-builder.3741027/)

### 6.4 What they avoid — and the honest state of the evidence

Torch-spam as the beginner tell is attested, but only weakly and only in old posts: builders in
2011 and 2014 say torches "don't look nice" indoors and that they avoid putting them on floors.
**Every one of those posts predates lanterns, campfires, soul variants, candles, glow lichen,
froglights and copper bulbs.** The modern lantern/candle/campfire vocabulary is real in practice
but **no substantive attributable written source for it was found**; the sources asserting it are
content farms and are deliberately not cited here.

**On paving a floor with glowing blocks, the evidence is weaker than the practice deserves.** The
one on-point community statement found — "Placing glowstone in random places in the floor is
considered a noobish approach to lighting large rooms" — is from a Planet Minecraft thread that
**returned 403 and could not be opened**. It is a search snippet and is marked here as
**unverified**, not cited.

**This engine does not need that citation, and should not lean on it. [authored]** §1 gives an
established, engine-native reason: light falls one level per step, so one lantern holds a
25-block-diameter sphere above the threshold. Paving is not a stricter reading of the gate — it is
a misreading of what the gate asks for. That argument rests on measurement, not on taste.

### 6.5 What could not be researched

Recorded so the gaps are not mistaken for absence of practice. **Reddit is entirely inaccessible**
to this toolchain (crawler blocked); **Planet Minecraft, minecraftmaps.com, wiki.ardacraft.me and
minecraft.wonderhowto.com all return 403**; the SearXNG fallback returned HTTP 429 on every
attempt and produced nothing. No named building channel's transcript and no builder interview was
obtained. Two wiki facts are contested and are **not** relied on above: whether a conduit lights
when inactive (two wiki pages disagree), and whether light passes a *closed* trapdoor at full
strength (no wiki statement found).

## 7. Caves and the inside of a body

A cave, or the inside of a creature, has no architecture to hang a lamp from, so §2's placements
(sconce, chain, sill) have nothing to attach to. This section is what a sculpted interior
(`delvec sculpt`, a form's `lights[].hull`) is lit by. Each rule is marked as above.

### 7.1 A cave's own light is in its surface, and much of it is overhead **[cited]**

Minecraft's own natural cave light is set into the rock, not stood on it:

> "Glow lichen generates naturally in the interior of caves (at any height) on the surface of
> stone … that are exposed to air" — [Glow Lichen](https://minecraft.wiki/w/Glow_Lichen)

> "Cave vines can be found in lush caves, hanging from the ceilings of the caves." —
> [Glow Berries](https://minecraft.wiki/w/Glow_Berries)

The real-world reference for a cave lit by living things puts the light on the vault:

> "glowworms are found in the Demonstration Chamber and on the ceiling of the Glowworm Grotto … a
> ceiling covered in glowworms" — [Waitomo Glowworm Cave](https://en.wikipedia.org/wiki/Waitomo_Glowworm_Cave)

**Consequence [authored]:** a natural source in a sculpted interior is **embedded** — it takes the
place of a block of the surface, flush with it — and it is placed over the walls **and the
vault**, not along the floor. A room lit only at floor level leaves its upper volume black, which
is what a walk of the spec-0087 demo level found in both of its bays.

### 7.2 An artificial source is hidden, its light is not **[cited]**

§6.1 records the practice: "You can cover torches with half slabs or stairs on floors and
ceilings." A lantern standing on a cave floor reads as someone having set it down there; behind a
partial block, set into the surface, only its light reads.

**Consequence [authored]:** an artificial-looking source in a sculpted interior is **recessed**:
it sits one block behind the surface, a stair or slab of the surface's own family stands in the
surface in front of it, and a one-block slot beside that cover lets the light out. The light
model ([`light.rs`](../../crates/delvec/src/compiler/light.rs)) counts a stair or slab as
opaque (§1), so the slot is the path it measures: three steps from the source to the room cell in
front of the slot. In vanilla the stair passes light through its open quarter, by the same three
steps, so the model and the game agree on this geometry.

### 7.3 Placement is staggered and irregular, never a grid **[cited]**

> "if you place everything only along the grid, it can become easy to break down the modularity
> of a scene at first sight." — Lea Kronenberger,
> [Balancing modularity and uniqueness in Environment Art](https://www.beyondextent.com/articles/balancing-modularity-and-uniqueness-in-environment-art)

The established mechanism for scattering things irregularly but evenly is a Poisson-disk
("blue noise") distribution:

> "Blue noise sample patterns—for example produced by Poisson disk distributions, where all
> samples are at least distance r apart for some user-supplied density parameter r—are generally
> considered ideal for many applications" … "practitioners tend to use either uniform random
> distributions (despite undesirable clustering), jittered/stratified sampling (which reduces but
> doesn't eliminate clustering), or more structured distributions which induce anisotropy." —
> Robert Bridson, *Fast Poisson Disk Sampling in Arbitrary Dimensions*, SIGGRAPH 2007 sketches
> ([PDF](https://www.cs.ubc.ca/~rbridson/docs/bridson-siggraph07-poissondisk.pdf))

**Consequence [authored]:** a hull light's density is stated as Bridson's `r` — the form's
`spacing`, the least distance between two sources — and the sculpt draws the sources as a maximal
Poisson-disk set over the candidate surface blocks, in the order of a seeded shuffle (ADR-0006).
Uniform random placement clusters and a jittered grid still reads as a grid; the disk does
neither.

### 7.4 What the numbers come to **[authored — measured on the spec-0087 demo level]**

From §1's `E − 3` rule and §7.2's three-step slot:

| source | light at the room cell | holds light 3 out to |
|---|---:|---:|
| embedded crying obsidian (10) | 9, in the cell it faces | 6 more steps |
| recessed soul lantern (10) | 7, in front of its slot | 4 more steps |

So a recessed source lights a band about four blocks deep from the surface it is set in, and an
embedded one about six. Measured on the demo level's bays (a release build of the engine that
carries this section): a 26-wide, 28-long bay lit only by recessed soul lanterns in its walls and vault left 437
of its floor cells below light 3 at a spacing of 5; five slender columns cut that to 235, and a
spacing of 3 on top to 104 — density alone does not reach the middle of a wide room. What did was
**putting surface into the middle**: one mass of flesh standing in a 19-wide bay, floor to vault,
turns the floor into a ring about four blocks wide, lit from both sides, and that bay measured 0
dark cells. The 18-wide crying-obsidian bay passed with two columns, because an embedded source
reaches two steps further.

The rule that follows, for a room lit from its own hull: **every floor cell within about four
blocks of a recessed source's slot, or six of an embedded source** — by the room's shape (narrow
it, or stand a mass in it), and then by density. Light set low in the walls lights the floor;
light set in the vault lights the upper space; a room needs both, as two `hull` entries over the
same surface (a dense band at floor height, a sparser one over walls and vault).

### 7.5 What could not be found

No published level-design source was found that states numbers for lighting a creature's
interior; the creature-interior references found (*Ocarina of Time*'s Jabu-Jabu's Belly, *Monster
Hunter: World*'s Rotten Vale) describe the look — organic walls, flesh, bone — and not how it is
lit. §7.4's numbers are therefore this engine's own measurement, not established practice.

## 8. Rule provenance

| rule | § | provenance |
|---|---|---|
| sky reaches two cells deep at night | 1 | **authored** — measured at `86944766` |
| emitter radius `E − 3`; the gate is a minimum | 1 | **authored** — measured |
| `DW0210` reports the build's whole dark set, split by whose cells are dark | 1 | **authored** — measured |
| passability is one shared collision table | 2 | **authored** — read from `crates/dsl/src/blockshape.rs` |
| motivated light | 3.1 | **cited** — Level Design Book, StudioBinder; dissent from Theodore |
| strong lights need a source, fills do not | 3.1 | **authored** — from Theodore's refinement |
| key / fill / rim; focal point and frame | 3.2 | **cited** — Level Design Book, Yang |
| light and dark as navigation grammar | 3.3 | **cited** — Jenssen, LDB, Shaver; **LDB rejects the framing**, and LDB ranks lighting at 40% certainty |
| light may reinforce but not carry a route | 3.3 | **authored** — from that dissent |
| landmarks orient | 3.4 | **cited** — Shaver, Lynch |
| light makes a landmark a beacon | 3.4 | **authored** — *no source found* |
| the eye reads contrast, not brightness | 3.5 | **cited** — Theodore 2005; LDB "Hollywood darkness" |
| "dark" means a ratio, not light 0 | 3.5 | **authored** — from 3.5 plus §1 |
| colour temperature is a learned code | 3.6 | **cited** — Theodore 2005, incl. the *Half-Life 2* inversion |
| soul variants are cooler *and* dimmer | 3.6 | **authored** — from §4 |
| emitter mechanics | 4 | **cited** — `minecraft.wiki`, per row |
| emission is measured against the pinned jar; three ids sit deliberately below the game | 4.1 | **authored** — measured |
| spawn floor is block light 1 | 5 | **cited** — wiki; **authored** that it sits below the gate |
| concealment, the light block | 6.1–6.2 | **cited** — forum threads, wiki |
| conceal by recessing, not by covering | 6.1 | **authored** — from §2 |
| "gradient" means palette | 6.3 | **cited** — Conquest Reforged |
| do not pave | 6.4 | **authored** — from §1; the community citation is **unverified** |
| a cave's own light is in its surface, much of it overhead | 7.1 | **cited** — wiki (glow lichen, cave vines), Waitomo |
| natural sources are embedded over walls and vault | 7.1 | **authored** — from 7.1 |
| an artificial source is recessed behind a partial block, its light let out by a slot | 7.2 | **cited** — §6.1 forum practice; **authored** — the slot geometry |
| staggered and irregular, never a grid | 7.3 | **cited** — Kronenberger |
| density as a Poisson-disk radius, drawn in a seeded order | 7.3 | **cited** — Bridson 2007; **authored** — the discrete, seeded draw |
| a recessed 10-emitter lights a band about 4 deep, an embedded one about 6; wide rooms need surface in the middle | 7.4 | **authored** — measured on the spec-0087 demo level |
| no source states numbers for a creature's interior | 7.5 | **authored** — a gap |
