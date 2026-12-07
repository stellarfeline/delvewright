# Making a prefab — the procedure

The one way a prefab is produced in this project, written as steps an agent
executes: one scene description to an admitted, rendered `.nbt`. Nothing here is
a plan; every step names a tool that runs today, and where one reaches less than
the whole step the step says so.

Behaviour references: [`grammar.md`](grammar.md) (what the back end does),
[`tools.md`](tools.md) (every binary and flag), [`compiler.md`](compiler.md)
(diagnostics).

**Two libraries, and they are not the same one.** The **rule library** is the
programs — `delvec grammar list` prints them and says so, `delvec grammar show
--program <name>` prints one, and they live in this repository. The **prefab
library** is the built pieces — `.nbt` and `.json` pairs a campaign binds, in
the *content* repository, reached through the `campaigns/` symlink (ADR-0007).
This procedure reads the first and writes into the second. Their counts have no
relation to each other, so a number taken from one says nothing about the other.

## 0. Which back end

**The box-split grammar back end** (`crates/delvec/src/grammar`, spec-0027). It is the
default and this procedure is written for it.

When the scene is not a grammar scene, the route is decided by this table. A
scene that matches no row is **escalated, not improvised**.

| The scene is… | Route | Why this route — and what is proven about it |
|---|---|---|
| a new structural piece — a building, room, passage, stair; generic (T1) **or** a specific named referent (T2) | **grammar program** (this procedure, §1–§8) | The adopted production route for both tiers. T2 is an input-modality property — the program is authored *against the referent* from the rule library's corpus; named referents are proven recognizable this way, and the grammar's IR is what makes iteration converge where freehand geometry regresses. |
| a variation inside an existing hand-built tileset (another keep room in the keep's own conventions) | **grammar program**, matching the tileset's palette/conventions | The Rust generators are maintained, not extended (§10). A generator's conventions are data to imitate, not a surface to grow. |
| a named referent that plausibly exists as a **community build** | check licence-gated ingestion first (`delvec schem` + `delvec prefab`, spec-0007); fall back to grammar | Availability is luck — the corpus audit found most schematic sources unverifiable or NC-tainted, so ingestion is an opportunistic shortcut, never the plan of record. Everything ingested passes the same audit/socket/lighting admission as generated pieces. |
| genuinely un-statable by axis-aligned boxes: a **smooth** curve, a diagonal, a profile whose step varies independently of the box, a vault bending on two axes at once, or an organic body (§6) | **`delvec sculpt`** over a form document (spec-0087; `tools.md` §2b): implicit solids — capsule, ellipsoid, disc, box, shelf — over the ground the body lies on, fitted to blocks, slabs and stairs | An authoring step, not an engine task. The form needs `ground` and an `entry` anchor and is refused `DW0951` without them, or with a glowing palette or a shelf steeper than one block per block; the body is refused `DW0952` when an anchor does not stand, the entry is off the walk from grade, or a body can get into a place and not out (read the `pockets:` line). Terrain is still not a form: it is a horizon's (`valley`). **Check §6 and `grammar.md` §2c first** — a stepped arch, a gable, a spire, a batter and a tapered vault are all one recursion (idiom 3), two roofs meeting in a valley are that recursion peeling a ring (idiom 3), and any shape with a mirror plane is a rule body written mirrored (idiom 7). All three were mistaken for this row. |
| terrain or backdrop *around* the playable scene | **surround layer** (`horizon`: `void`, `ocean`, or the `valley` surround of the spec-0026 library), never a prefab | A surround is analytically known so the proofs can read it; modelling vanilla worldgen was evaluated and rejected (the compiler cannot see server terrain without re-implementing its noise — a folklore hack). |
| an atmosphere-tier set-piece whose power is composition — scale contrast, approach framing, lighting (T3) | **no current route — escalate to the owner** | T3's missing layer is presentation (lighting/fog/camera), not geometry. Composition is art direction and is design work. Attempting it through any row above produces the geometry and loses the scene. |

And the composition rules — how the routes combine into an area:

- **The one assembly chain**: piece (any route above) → `delvec prefab` admission
  → pool declaration → **compiler-as-jigsaw layout** (the compiler is the
  jigsaw; sockets are a connectivity vocabulary, not runtime mechanics) →
  edit scripts for L2/L3 fixes → relight → validation renders. There is no
  second chain.
- **Grammar pieces enter areas by direct placement only**: the export
  emits no jigsaw connectors, so a grammar prefab cannot join a
  `prefab_pool` until a socket is carved (§7) — and connector *emission* is an
  open design, not improvised.
- **Intent flows one way**: a reference image (`tools/creator/refimg.py`) conditions
  the human and the program; a similarity score (`tools/creator/refscore.py`) RANKS
  candidate expansions on the contact sheet and can never gate or veto —
  structurally enforced (`DW0725`/`DW0726`). Generate N seed-varied
  candidates, machine-order, **human picks one**. No image is ever
  voxelized into geometry (red line).
- **Fixes go through edit scripts, not regeneration**, once a piece is placed:
  the edit script is versioned, deterministic, and re-proves walkability and
  lighting after replay; hand-editing world files is not an authoring surface.

## 1. Fix the scene description first

One or two sentences, written down before any tool runs, naming: what a body
does in the space (walks through / drops into / fights in / is watched from),
the material feeling, and any element the campaign will need to attach to.

It is written first so that §5 has something to judge against. A description
invented after the render is a description of the render.

**Fix the region in the same breath** — not after the program is authored. It
is chosen from what the scene needs and from nothing else: there is no size a
design has to stay under, and a zone of any extent exports (§6). Record the
chosen region and seed **where the next person will look**, since the program
JSON does not carry its own region. Which place that is
depends on what the piece is for, and one of them is written for you:

- **A campaign's zone** names them in that campaign's `zones.json`, beside the
  program, with the gates it claims (§4). That file is what
  `delvec grammar audit --campaign-root` re-expands from, so the record is the
  thing CI runs.
- **A piece for the prefab library**, with no campaign yet, needs nothing extra:
  the expand writes the region and the seed into the metadata's
  `license.provenance` sentence beside the machine-readable
  `license.generated_by` row (§8, §9).

So the record to make by hand is the campaign one. Write the region down in the
scene description too while it is still a decision — after the expand it is a
measurement of what was built.

**One exception: a piece that details a site-plan place (stage 6, spec-0050)
has its region HANDED, not chosen.** `delvec allocation <campaign-dir>
<place>` prints the frame's extents, the datum, every seam with its opening
(an inclusive box, as its two opposite corner cells: every cell between them is
in the opening) and the face class it must be answered with, the owed anchor names and the whole's
palette; the piece is authored against that and nothing else, and must be
exactly the handed extent — `DW0843` refuses undersize exactly as oversize.
The output is derived from the site plan on every invocation and is an input
to nothing; ask again whenever it is wanted. The program that answers it is written at `programs/<place
stem>.json` inside the campaign, reading the handed values through
parameters under the `handed/` prefix, and is expanded, judged, frozen and
bound by **one verb**, `delvec detail <campaign-dir> <place>` (spec-0058;
[`tools.md`](tools.md) §1) — nothing of the allocation is re-typed into an
`expand` flag or a `details[]` row.

## 2. Choose the palette by MEASUREMENT — screen, measure the mix, then LOOK

**Never name a block from memory.** Block names are not descriptions of block
appearance and repeatedly are not close: `packed_mud` is orange (142, 107, 80),
`lightning_rod` is signal orange (197, 111, 83), `dried_kelp_block` is a woven
olive-green (46, 55, 36).

Three steps, in this order. Do not stop after the first.

**2a. Screen the shelf.** State the fiction as constraints on measured axes, not
as a guessed hex. Constraints eliminate; they never score.

```sh
python3 tools/creator/block-appearance.py --screen \
    --where full_cube --where 'L>=0.75' --where 'L<=0.95' \
    --where 'C_mean<0.02' --where 'texture_range<=0.30'
```

`L` is Oklab lightness, `C_mean` is how coloured the block is (0.03 is the
shelf's own 30th percentile — below it a block reads as a neutral), and
`texture_range` is how loud its pattern is (`white_concrete` 0.006,
`stone_bricks` 0.221, `dried_kelp_block` 0.419). `form=slab`,
`family=minecraft:sandstone`, `not tinted` and `not gravity` are facets too. The
example above takes 1146 blocks to 14.

`--near '#rrggbb'` still ranks by colour when you genuinely have a target hex,
and `--id` still answers "what colour IS this".

**2b. Measure the mix, and never trust its mean.** A weighted paint is reported
by four numbers:

```sh
python3 tools/creator/block-appearance.py --mix 'sandstone=3,smooth_sandstone=3,andesite=4'
python3 tools/creator/block-appearance.py --mix 'deepslate[axis=y]=3,stone=1'   # states, properties and all
python3 tools/creator/block-appearance.py --program my-piece.json   # every role + inline fill
```

`chroma_mass`, `chromatic_area` (what fraction of the wall is coloured rather
than neutral), `loudest_member` **named with its area share**, `dominant_hue`,
and `void_area` — `minecraft:air` is a member like any other, so a role that is
45% holes says so instead of reporting a solid wall's numbers. The mean is printed and is never the verdict: swapping half a
sandstone mix for calcite and polished diorite moves the mean 13.5 RGB units —
nothing — while the chromatic area falls 60% → 30%, which is a different
building. The craft rule the numbers serve is 60/30/10: **the loud member gets
10%, not 60%.** A paint written in the scope's own axis frame — `{"local": …}`,
which is how any orientation-carrying role is written — is the same states, so
it is measured like any other.

Every report leads with its binding count as **`examined of declared`**, where
declared is the palette's own role count plus each inline fill. Read those two
numbers before the colours: `18 of 18` is a measurement of the palette, `8 of
18` is not, and a declared paint the tool could not read is named with its
reason and exits 2. A zero binding is a finding, not a pass.

**2c. Look at it.** A shortlist is not a choice.

```sh
python3 tools/creator/block-appearance.py --screen --where full_cube --where 'L>=0.75' \
    --mix 'calcite=6,diorite=3,white_concrete=1' --sheet --seed 7
```

writes `.sheets/palette/swatches.png` — every survivor tiled and labelled, and
every candidate mix as its seeded weighted tiling, which is the wall at distance
zero. No GPU, no world, under a second. **Then read the PNG.** Measurement can
prove a mix is not warm; only a look decides it is right.

What the numbers cannot decide, stated so you do not wait for them to:

- **Whether the palette reads as the referent.** "Île-de-France limestone" vs
  "Egyptian sandstone" is cultural reference; no statistic contains it.
- **Role fitness.** The screen above returns a light source, a gravity block,
  wool and a metal — all right on every measured axis, all wrong for a wall.
  Light emission lives in game code and is in no vanilla data branch at all.
- **Pattern at distance.** Whether `stone_bricks` still reads as masonry twenty
  blocks away is a render question — step 5's contact sheet.
- Biome-tinted blocks (`*_leaves`, grass, water) are flagged: their number is
  the untinted texture and the world will not look like it. `--exclude-tinted`
  drops them.

**When the tool cannot run.** It needs two things that are not always there: the
pinned block registry at `crates/dsl/data/blocks-1.21.11.json`, and a
1.21.11 client jar (`--jar`, `$DELVEWRIGHT_CLIENT_JAR`, or
`~/.delvewright/client/minecraft-1.21.11.jar`). Missing either one is a named refusal that
says which. **The step does not become optional** — it becomes a different
source of measured names: the rule library is a corpus somebody already
measured, so take roles from it (`delvec grammar list`, then `delvec grammar show
--program <nearest>`) and bind by editing a role that already exists rather than
by recalling a block. Record where each name came from beside the role, as you
would record a hex. The one thing you still may not do is invent a name: an id
that is not in 1.21.11 is refused at export by `blocks-exist` (`grammar.md` §4b),
and an id that exists but looks nothing like its name will pass every gate and be
caught only at §5, by eye.

## 3. Author the program as JSON

The Program is the data; how it is produced is the author's choice, by hand or
by a script that emits it, and a script is checked in beside it as provenance
(the skill's *New pieces*, step 3, states the rule).

**Read the idiom index first** (`grammar.md` §2c). It is ten techniques with a
runnable program each, and it is the part of the language that no type signature
shows: how a repetition, a taper, an opening, a decay gradient, a symmetric
aperture, a sconce and one rule called with different content are actually
written. A scene that looks impossible is usually one of the ten.

**A second instance of a shape is never a second copy of its rules.** Three
things a caller can hand a callee, cheapest first: nothing, because an
`absolute` size takes an expression over the scope's own extents; a turned frame
via `reorient`; and a paint, a size or a role via `bind` (idiom 10). Copying a
rule to change one of those is how a program grows a family that nothing keeps in
step.

```sh
delvec grammar list                                # what exists — incl. `idiom-*`
delvec grammar show --program idiom-shape          # the technique, runnable
delvec grammar show --program store-room > my-piece.json
```

Then start from the corpus, never from the schema. The rule library is a
few-shot corpus this project legally owns (spec-0027 §2). Editing the nearest rule is
what made the worked example pass its first check; writing the IR from its
documentation is the slower path.

Then edit. The IR surface is `grammar.md` §2. Four things worth knowing before
you write:

- **Two guards that can both hold are a probability, not a priority.** A
  decision needs mutually exclusive guards — and the arm for "none of the above"
  is **`otherwise`**, which is the only precedence the language has. It is also
  what terminates a recursion: without one, a taper ends in `NoApplicableRule`
  the first time its guard fails.
- **`rounding` is owed by every surface, not only by floors.** The default
  truncates and never writes the remainder, and an unwritten cell is air — a
  floor with a hole at the far end, a wall with a slot of daylight along its top
  course, a ceiling open at one corner. No gate reads any of them. Use
  `"rounding": "start"` (or `end` / `middle`) on anything a body stands on,
  walks past or looks at. On a split with exactly one relative piece of weight 1
  it is inert, because the axis already divides exactly.
- **A palette role can be a weighted list, and `minecraft:air` is a legal
  member.** That is the whole of decay and rubble, and a role bound to a single
  block is why a piece renders as one flat material. The JSON is in `grammar.md`
  §2; a mix never moves a block, only what is written in it.
- **A block state with a `facing=` does not turn when the piece does.** A rule
  whose frame opens with `z(largest)` is handed two different orientations by
  two different boxes and paints the same state in both. Pick the state with an
  `orientation` guard, or the piece faces the wrong way with every gate green.

### Say where a body goes — the spatial contract

The rules above say what blocks stand where. They do not say what the building
**is**: which of its voids are rooms, which are out of the walk, where its doors
are, and what a neighbouring piece may mate with. That is the **spatial
contract**, and it is written here, in this document, beside the rules — a
`claim` node naming each body of space, and one `contract` block classifying the
names. **The authoring surface, with a worked example, is
[`grammar.md`](grammar.md) §2d** — that is the section to open, and it is the
only one that says how; `delvec grammar show --program spatial-contract` prints a
runnable one.

**Write one whenever the piece has more than one way in and out.** §4's
`traversable` judges a piece that has none — it derives the sides the piece
opens on from the blocks — but what it proves then is that some sides of the
region are joined, not that the ways in you *meant* are, and it says so where it
prints its count. A contract makes them declared ways in, gives each one a class
(`walk`, `stair`, `barred`), and is the only way to state a way out the blocks
cannot show: a piece entered from **above** has no open vertical side at all, so
that gate binds **zero** and reds until the face is declared. A piece is also
worth contracting whenever a campaign will place it next to something: the face
contract is what the compiler mates seams with (§9).

**An `exterior` edge is one claim per space, not one per door.** The faces it
exports are *derived from the blocks*: an exterior edge that names no `via`
exports one face for **every** outer face of the region its space actually
reaches. A space that reaches one — a straight north–south passage, which is
what `spatial-contract`'s worked example is — exports one face per edge, so
"one edge per end" looks right there. A space that reaches two, which is what an
L-shaped passage is, exports two per edge, and writing an edge for each end
exports each end **twice**. Declare one exterior edge per space-to-outside
relation and read the `contract-exterior-faces` line to see what it exported.

**Declaring one is not a two-line addition, and there is no flag to stage it.**
The moment a `contract` block is present, nine obligations run at every door
that reads the piece — `delvec grammar expand`, and `delvec prefab audit` again
afterwards. They are catalogued with what each binds to in `grammar.md` §2d, and
in summary they ask that every claimed name resolve, that every standable cell
lie in something declared, that an `enclosed` space actually be closed except at
a claimed opening, that every declared edge be walkable on the bytes, and that
every anchor land in a declared element. A gate whose population is honestly
empty is withheld with its reason printed rather than passed. Budget the
contract as part of authoring the piece, not as a fix applied to a finished one.

```sh
delvec grammar check --file my-piece.json          # structure only; fast
```

`check` finds unknown rules, unknown roles, split/child mismatches, unmatchable
guards, an unknown document `version`, and a construct newer than the version the
program declares — all without a region or a seed. Run it after every edit — it
costs nothing. A program started from `show` already declares the current
version, so the version refusals only fire on one hand-edited by someone who
lowered it.

**It is a typo check, not a design review, and it will not once tell you the
piece is wrong.** Every defect it can see is a name, an arity or a version: a
role that is not bound, a rule that is not defined, a split with the wrong number
of children. It has no region and no seed, so it never sees geometry. Call the
mirrored rule on both sides of a symmetric split and the aperture chamfers the
wrong way for half its height — `ok`. Move a sconce course five courses up the
wall — `ok`. Build a parapet two courses high so the anchor behind it looks
into stone — `ok`. Those are found at §4 by the gates, and at §5 by looking.
Budget `check` as insurance against a slipped keystroke and nothing else.

## 4. Expand, and let the machine judge

```sh
delvec grammar expand --file my-piece.json --region 9x6x21 --seed 1 \
    --traversable --id my-piece -o out/
```

Writes `<id>.json` (prefab metadata), `<id>.report.json`, and the blocks: one
`<id>.nbt` for a region within 48 on every axis, or a set of `<id>.x<i>y<j>z<k>.nbt`
tiles for a region past it, in which case `<id>.json` is the manifest (§6). Which
one you got is a fact about the region, and the rest of the loop asks for
whichever file is there.

**What `<id>` is.** It is the prefab's identity: it names every file above and
becomes the datapack structure path, so it may contain only lowercase letters,
digits and hyphens. `--id` sets it. Without `--id` it defaults to the rule
library's program id (`--program`) or **to the input file's stem** (`--file`) — so
`var-B.json` asks for the id `var-B`, which is refused, before anything is
expanded or written. Name the file in lowercase kebab or pass `--id`.

The program's own `name` field is **not** the id and never becomes one. It
identifies the *program* in the metadata's provenance row
(`license.generated_by.program`), where an underscore is fine; the artifact is
named separately because one program expands into many prefabs at different
seeds, regions and parameters.

The id is knowable from the inputs alone, so an unusable one is refused up
front, with nothing written. (The region is not on this list: a region past the
48-block cap is not an error — it tiles. See §6.) A verdict line is printed only
once the prefab exists, so a `pass` never sits above a failure.

**Gates** (a red gate writes no `.nbt`; exit 4):

| Gate | Claim |
|---|---|
| `blocks-exist` | every block state the model paints exists in 1.21.11, properties and values included |
| `shape-complete` | every placed state writes its shape-carrying (`multipart`) properties, so no wall, fence or pane places as an isolated post (`DW0735`) |
| `states-complete` | every placed state writes **every** property its block has (`DW0737`). An omitted property means whatever a running server decides, and nothing that reads the piece before it runs — the render you check it against, the walk, the diff — can know which |
| `oriented-fills` | an orientation-sensitive state was filled only under a frame that leaves it alone, a passed `orientation` guard, or the scope's own axis frame — `{"local": …}` on the paint, which resolves its directions through the scope at fill time (`DW0736`; an image the pinned vocabulary cannot determine is refused as `DW0738`). The one gate with three answers: a world-frame state whose scope stood in the identity frame only because a reorientation request resolved to a no-op at THIS region's proportions is `undecided`, not passed (`DW0742`) — it refuses nothing, and the fix is either mechanism above |
| `non-empty` | the expansion built something |
| `stair-shape` (only when the piece holds a stair) | every written stair `shape` is the one vanilla derives from that stair's own neighbours (`DW0801`). A stair's `shape` is not stored — the world recomputes it on the first horizontal block update — so a wrong one survives the `.nbt`, the render and the contact sheet, and resets in play. A stair that writes no `shape` makes no claim and nothing can disagree with it |
| `fluid-contained` (only when the piece holds fluid) | every fluid cell is a source, and no source has an open cell beside or below it (`DW0800`). A run direction that leaves the piece's own outer face is counted and never judged here — a shoreline piece's water is the sea — and reported as a finding on every piece that has one. The compiler decides it at placement (`DW0318`): fluid outside every placed piece is refused under a void horizon and is fine under an ocean one |
| `traversable` (`--traversable`) | a body can walk between every pair of the piece's ways in and out — its declared `exterior` edges where it has a spatial contract, and otherwise the sides of the region its standable floor reaches, whichever those turn out to be. It asks the piece which faces it opens on, so a passage that runs east–west, or turns a corner, is judged the same as one that runs north–south. The paragraphs below say what the binding count is counting and what a red does. Add `--allow-falls` for a piece entered by stepping off a ledge |
| `symmetric` (`--symmetric x\|y\|z`) | the piece is its own mirror image across the mid-plane of that world axis, compared by presence rather than by block state |
| `reachable-floor` (`--reachable-floor`) | every cell of floor **under a roof** can be walked to from the grade entrance |

`--traversable` is opt-in because it is a claim about a *kind* of piece: a room
with one way out has nothing to walk through and would fail it correctly and
uselessly. **Pass it whenever the piece is a passage, a stair or a route** —
that is most of them, and a route nobody proved walkable is the defect the gate
exists for. It does not matter which way the route runs: the gate reads the
sides the piece actually opens on, so a corridor along `X`, a corridor along
`Z`, and a passage that turns a corner all get the same question.

**The binding count means one of two things, and the gate's own detail line says
which.** With a spatial contract it is **declared ways in and out** — the piece's
`exterior` faces, on whichever sides it declared them, each named with its class.
Without one it is **open sides derived from the blocks**: a side of the region
its standable floor reaches, counted as sides and not as cells. A derived side is
a side the floor happens to reach — a terrace edge, a ledge, a gap nobody meant
as an entrance — so the line prints *these are not doors* beside the number.
Both kinds go through the same walk, so one piece with and without a contract is
judged by the same rule.

**Fewer than two ways out is a refusal, and it names both repairs**: open or
declare the second way out, or stop claiming the piece is a route. A room with
one door belongs there and should not carry the flag at all. A piece entered
from **above** belongs there too, and that one *is* a route: its opening is the
one a derivation cannot read, because a standable cell never lies on the
region's top or bottom plane. It binds **zero** until the face is declared, and
a contract exports a face on any side, `up` included. A red here writes no `.nbt`, so this
is not a warning to ship past.

`--traversable` is a claim about the **route only**. The ways in it joins are at
ground level, so a green `traversable` says nothing about the storeys above: a cathedral has
passed it with 45% of its floor reachable and nothing at all reachable above the
nave. **Pass `--reachable-floor` whenever the piece has an inside a body is meant
to walk around** — it is the gate that catches the upper level with no stair.

**The one piece to leave it off: a one-way descent.** A level a body drops into
and does not climb back out of is unreachable on foot *by design*, and the engine
has no way to be told — the predicate that would answer it is internal to the
crate, so no flag, no report field and no metadata carries the claim. So
`--reachable-floor` is not a gate such a piece can satisfy: `drop-shaft` at
9×12×9 seed 1 fails it with 28 of 63 roofed cells unreached, and a red gate
writes **no** `.nbt`, so passing the flag anyway does not ship a piece with a
known red — it ships nothing. Expand without it and read the always-on
reachability line instead, where the lower level appears as an
`unreachable_sheltered` pocket with its bounding box. That pocket is the design,
and nothing here can tell it from a room with no way in, so say which it is in
the §1 scene description and the report has a reader who knows.

Every gate reports a **binding count**. A gate that examined zero objects is
printed as a finding, not folded into the pass; so is a program that declared no
anchors. Read the findings.

**A zone belongs to its campaign, and its campaign runs the same gates over it.**
A program that becomes one of a campaign's zones goes to
`campaigns/<campaign>/design/programs/`, and is named in `zones.json` beside it
with the region, the seed and the optional gates it claims. `delvec grammar audit
--campaign-root <content repo>` then expands and judges every zone there; it is
judged at the campaign's release, by the engine it pins, never by the engine's
CI. A program file that directory carries and the manifest
does not name is a finding — without that, a zone nothing checks and a zone
nobody wrote look the same.

**Measurements** (numbers, no verdict — deliberately not dressed as gates): fill
ratio, distinct states, standable cells, footprint area and perimeter,
silhouette complexity (1.00 is a plain box), the five commonest blocks with
their shares, and **reachability**. Use the shares to see monoculture; the craft
gates that would *fail* on it are not built (see §6).

The reachability line runs on every expansion, flag or no flag, and reads:

```text
reachability   2267 of 4982 standable cell(s) reachable on foot from 182 grade
               entry cell(s) (45.5%) · 2128 sheltered · unreachable 237
               sheltered + 2478 open to the sky, in 57 pocket(s)
    pocket  84 cell(s), 84 sheltered — x 12..18 y 23..23 z 81..92
```

**Unreachable floor under a roof is a room with no way in, and it is raised as a
finding with the boxes to go and look at.** Unreachable floor open to the sky is
counted and left alone: a roof is standable and nobody walks it, and no engine
can tell a roof from a terrace. `entry_cells` of zero means nothing on a side
face at grade is standable — the measurement found no way in, which is a binding
of zero and not a building full of stranded rooms. Read the numbers before the
shots: 42% is a picture that renders perfectly.

If the region is wrong the tool refuses. A refusal is the correct outcome — a
region too small never yields a smaller building. A **sized** rule that does not
fit names itself and its requirement; a **guard-exhaustion** refusal
(`no alternative of rule "…" applies`) names every rejected alternative's
failed conditions with both operands as evaluated at that scope, the scope's
own dimensions, and the derivation path that reached it (`grammar.md` §4).

## 5. See it before believing it

```sh
delvec render piece out/<id>.nbt   -o shots/ --size 640   # one structure template
delvec render piece out/<id>.json  -o shots/ --size 640   # a zone that shipped as a tile set
```

**One thing is said about the piece before a single frame is planned, because
it is not visible in a picture** (`DW0895`, `compiler.md` §5). Light is not
judged here: it is checked on the whole world and on each region, never on a
prefab. The report says how much of the piece's roofed floor no body can walk to,
which pockets it forms, and — where the walk was turned back by the step rule —
the cell to open. The same report runs on `delvec viewer`.

Which of the two the expand wrote is a fact about the region (§6); pass whichever
file is there. The manifest reassembles the tiles first, so every camera below —
the orbit shots and the eye shots alike — frames the whole zone and a body can
look straight across a cut. A single tile is refused: reviewing one would show a
building sliced at a packaging plane.

**Know what the set can and cannot show you before you judge anything by it.**
The planned cameras are fixed: yaw, pitch and field of view are properties of
the shot kind, and `--size` and `--textures` change the pixels, not the
viewpoint. So without asking you get four corner three-quarters, a plan from
straight overhead, one view down at each socket and each anchor, one level
view out of each anchor and one room shot stood back along its facing — and
**no square-on elevation of any face**. Every
planned exterior camera sits on a corner bearing, and the only planned level
camera stands inside the piece. A west front, a gable end, a facade with a rose
window in it: nothing in the planned set photographs one flat-on, and a facade
judged from a three-quarter is judged at a slant. `--view` is the flag that aims
one, and it is the third kind below.

The authority on what each camera did is `<id>-shots.json`, not this page: it
names every shot with its kind, yaw, pitch and field of view, and it is written
on every run.

Three kinds of camera. Two are planned for you; the third you aim.

**Orbit cameras** — four exterior three-quarters, a plan cutaway, one per socket,
and one per anchor showing where in the piece that anchor sits — are fitted to
the model from outside it. They show massing, silhouette and layout. On a roofed
piece the *exterior* ones show the roof: eleven orbit shots of a 16×9×26 ward
that is 81% solid rock are eleven pictures of the same grey slab, and none of
them can tell you the piece has a corridor in it.

**The plan shot is the exception**, and on a piece whose identity is a route
rather than an elevation — a passage, a junction, a stair — it is the only
planned camera that sees the route at all. `<id>-top.png` is marked
`"cutaway": true` in the manifest: the roof comes off, so what is in the frame is
the floor. **A hand-aimed `--view name=…,face=up` is not the same shot** — it is
`"cutaway": false` at the same pitch unless the view says `cutaway=true`, so by
default it photographs the roof. Reaching for "let me look down at it" with
`--view` gets the one picture `top` already replaced.

How well a plan reads off it is a question about the palette, not about the
camera: a piece in one flat material shows its corridors as clean voids, and a
loud mix flattens them into the same noise as the mass. When the plan does not
read, the complement is a `--view` aimed square at **each open face** — `--view
name=east-mouth,face=east` — which is also the only way to see a doorway's shape
head-on. Judge a route from the plan and the mouths together.

**Eye cameras** stand *inside*, at a body's eye height (1.62), at each declared
anchor, looking the way that anchor faces — `eye-<anchor>.png`. This is the shot
that shows the doorway's shape and proportion, what is in front of a body, how
the walls read, and whether an anchor is looking at the thing it is about. Read
these first.

**A piece that declares no anchor gets none of them**, and the run says so in its
binding count (`0 eye-level shot(s) over 0 anchors`). That is the same finding
§4 raises as *the program declared no anchors* — the piece has no place a
campaign can name, and no camera stands inside it. Go back to §3 and `mark` the
places before judging the piece by its pictures.

The eye point is resolved, never assumed. A prefab is mostly solid, so an anchor
cell often holds a gate or a barrel; the camera then steps back along the facing
so the anchor's object stays in the foreground, and says so (`DW0727`). An anchor
with no body cell within three blocks gets **no** eye shot, and that is named too
— per anchor and in the run's binding count.

**Room cameras** (`room-<anchor>.png`) keep the anchor's facing and stand the body
back along it to the far side of the space the anchor is in. An eye shot shows
what a body on the anchor faces; the room shot shows the room. Judge whether the
piece is the approved room from the room shots, and whether an anchor looks at
what it is about from the eye shots. To see a room along a direction no anchor
faces, `--view stand=<anchor>,look=<cardinal>` stands the same body looking that
way. An eye-level frame that is mostly a surface within arm's reach is **blind**
(`DW0893`, a report): the message names the room shot to open instead.

**Views** are the cameras you aim, `--view` per camera, appended to the set under
a name you choose. Neither planned camera is square-on at a face: the exteriors
are corner three-quarters and the eye shots are inside the piece, so a building
whose identity is one elevation — a west front, a gatehouse, an approach face —
has no picture until you ask for one.

```sh
delvec render piece out/<id>.json -o shots/ --size 640 \
    --view name=west-front,face=north \
    --view name=long-flank,face=west
```

A view is a bearing plus a subject box: `face=<north|south|east|west|up|down>`
(or `yaw=<deg>`), on `of=model` by default or on any anchor the piece declares.
A `face=` view frames **that face** — a 93-block-deep nave does not push its own
west front into the distance — so `zoom=` is a choice, not a number you have to
find. The full key list is [`tools.md` §4](tools.md).

Do not reach for a forecourt anchor instead. A level eye camera with a 70° field
reaches about `0.7 × distance` above eye height, so a 20-block front needs some
26 blocks of standoff; an anchor on the parvis looks straight through the doorway
and never sees the façade, and building a forecourt long enough to frame it
shrinks the whole piece in every exterior shot.

A view is refused before anything renders if it names a subject the piece does
not declare or a name a planned shot already has. A view that comes back as flat
background is an empty frame (`DW0727`) and is re-aimed, never read as an answer.

Every run writes `<id>-shots.json` beside the images: which file is which camera,
and for each eye shot the cell the body is standing in, how it was chosen, and
how many open cells lie ahead of it before something stops the view. A nudged
camera is invisible in its own frame, so it is written down instead.

Four shapes worth knowing when you read the set:

- A **flat grey rectangle** is outside the piece. A per-piece render has no
  neighbours, so a view that leaves the template shows background. An eye shot
  that is *nothing but* background is reported as an empty frame (`DW0727`):
  that anchor is aimed at nothing in this piece.
- Anchors are declared with a cardinal facing only, so an eye shot is level.
  A shot that is mostly near wall is telling you the anchor stands against one —
  `DW0893` says so when more than half the frame is within arm's reach, and the
  manifest's `sight` block gives the fraction.
- **An anchor close to a tall front photographs the doorway, not the front.**
  The camera is level with a 70° field, so it reaches roughly `0.7 × distance`
  above the eye: three blocks out, the frame stops about two blocks up, and a
  twenty-block west front needs some twenty-six to fit. Stand the anchor that
  far back or the shot looks straight through the opening at eye height and
  returns background. Every other camera in the set points down; none tilts up.
- **A parapet is one course.** An eye stands 1.62 above the cell a body occupies,
  so one course tops out below it and the body looks over; a second course spans
  the eye line and stands across the view — the manifest reports zero clearance,
  stopped by the parapet itself.

Compare against the description from §1. The gates prove the piece is buildable
and walkable; they say nothing about whether it is the scene that was asked for.

## 6. What the grammar cannot do — escalate, do not improvise

Each of these was established by running it, except the two marked otherwise:

- **No block entities and no NBT.** No chest loot, no sign text, no spawner, no
  banner. Anything with a payload is bound by the *campaign* against an anchor
  (`loot`, spec-0021; `signs`, spec-0128 §8), never by the piece. So the piece
  must **declare an anchor** at the cell of every such thing.
- **Entities: item holders, saying what they look like, and nothing else**
  (spec-0111 §3.1). A template's `entities` may carry an item frame, a glow
  item frame or an armour stand — a grammar program places one with `holder`
  on a `mark` (`grammar.md` §2b), a hand-written generator writes it and calls
  `invariants::assert_entities_are_holders` — with only its scene properties: a
  frame's `Facing`, `ItemRotation`, `Invisible`; a stand's `Rotation`, `Pose`,
  `Small`, `ShowArms`, `NoBasePlate`, `Invisible`. Its item, lock flags, slot
  locks and tags are the engine's (`DW1036`), any other entity kind is
  `DW0730`, and the build ships the template with no entity at all: it summons
  every holder itself. The holder's cell carries an anchor, which a `loot`
  entry or a `collect`'s `holder` fills. A frame hangs on the solid block
  behind its face; a stand stands on a solid block with two clear cells over
  it (`DW1037`).
- **No jigsaw connectors.** The export emits none. A grammar prefab is usable as
  a single-`prefab` area as it stands; for a `prefab_pool` a socket is carved
  afterwards (§7).
- **Light, measured.** The export runs the engine's own block+sky flood over the
  bytes it just froze and writes the profile with the binding it was taken over.
  A piece with nowhere in it to stand keeps `unmeasured`, which is the true
  answer there. §7 is the same measurement through the other door, for a piece
  that came from somewhere else.
- **No axis limit.** A vanilla structure template holds 48 blocks per axis, and
  that cap is an internal packaging detail the toolchain absorbs: an expansion
  past it is written as a set of `≤48` tiles plus one manifest, cut
  deterministically from the region. It reaches neither the design nor the rest
  of the loop — `delvec render piece` and `delvec prefab audit` take the manifest
  and treat the zone as one thing. *Established by running it.*
- **Axis-aligned boxes only**, and the true statement is narrower than it
  sounds. What is genuinely out of reach: a **smooth** curve (the steps are
  integers and integer arithmetic has no square root, so a circle is a polygon
  whatever you do), a diagonal, a profile step that varies independently of the
  box's own dimensions (there is no positional index), and a vault bending on
  two axes at once. A round tower and an organic cave wall are on that list.

  What is **not** on it, and is regularly mistaken for it:

  - a stepped arch, a gable, a ramp, a spire, a tapered vault and a battered
    wall are one recursion whose per-step extent is arithmetic on the remaining
    dimension — `grammar.md` §2c idiom 3 — and with the paint inverted the same
    program is the opening rather than the mass;
  - **any shape with a mirror plane.** A frame carries a direction as well as a
    mapping, so `reorient`'s `mirror` hands a body its own reflection: one rule
    and a reflection of it give a chamfered octagon that re-centres itself at any
    width (idiom 7), and `--symmetric <axis>` gates the claim;
  - **two roofs meeting in a valley.** Two prisms crossing union to a
    plus-shaped course, and a plus is a partition: the recursion peels the ring
    of its box instead of insetting it, and the two pairs of ring slabs are the
    same taper entered one step apart. Four rules give a cross-gable with a true
    valley at every re-entrant corner and both ridges at one height, at any
    size (idiom 3).

  *Read from `crates/delvec/src/grammar/orient.rs`, and the exceptions are demonstrated
  by `idiom-shape` and `idiom-mirror`.*
- **No terrain** — no noise, no heightfield; height variation comes from splits
  and recursion. *Same source.*
- **No craft gate.** spec-0027 §4's palette-role budget, gradient and depth rules
  are not built, and what blocks them is named in
  `crates/delvec/src/grammar/gates.rs`: the budget is defined per *material family* and
  nothing here can decide what family a block is in. Until it exists, monoculture
  and flatness are caught by looking (§5), not by the machine.

## 7. Admit it

```sh
delvec prefab audit    out/<id>.nbt          # a TILE SET passes out/<id>.json instead
delvec prefab socket   out/<id>.nbt --pos X,Y,Z --facing <dir> --opening 3,3 \
                     --name <ns>:<name> --target <ns>:<name> --pool pool/<name>
delvec prefab lighting out/<id>.nbt --write
delvec prefab planes   out/<id>.nbt --write  # walk_y, and waterline_y if it authors water
delvec prefab audit    out/<id>.nbt          # again, after the edits
```

**`planes` is on this route because this route's pieces have no generator.** A
generated piece's `walk_y` and `waterline_y` are read back off the blocks by the
generator that laid them; a piece admitted here was laid by somebody else, and a
number typed into its document is a census of an object that can be read. Run it
after `socket`, which changes what a body can stand on, and before the second
`audit`, which holds the `waterline_y` it wrote to the piece's own bytes
(`DW0887`) and everything else the document claims about them to the same bytes
(`DW0888`): the walk plane a body stands on, every anchor's cell and range, a
trap anchor's dispenser socket and trigger block, and every connector's opening —
a socket declared over a cell the piece never opened is refused here rather than
mating a corridor into a wall. What it prints is a measurement with its denominator: a walk plane
dragged one course down by a single stray standable cell reads as `1 cell(s)
stand on that plane, of 223 standable`, and that is the sentence to look at
before the number is believed.

**A single-template piece hands `audit` the `.nbt`, never the `.json`.** The
metadata beside a single template is not a manifest, and passing it is `DW0732`
at exit 2. Only a zone past the 48-per-axis cap has a manifest to hand it, and
the next paragraph is about that zone.

`delvec prefab anchor` is the fourth step of the chain and is **not on this route**:
it writes a place — and what that place is FOR — into an anchor of a piece whose
producer could not, which is a hand-built or ingested piece. A grammar program
declares its own anchors with `mark` (`grammar.md` §2b), role included, and they
are already in the metadata by the time this step is reached. Nothing here writes
a **catalog card** either — that document belongs to the ingestion route (§0), not
to a piece this project generated.

**Where the entry point is declared, per route.** A piece the party arrives in
says so with `"role": "entry"` on the anchor at that cell (§9), and nothing else
makes an anchor the entry — a name never does. On this route write it on the
`mark`; on the ingestion route write it here:

```sh
delvec prefab anchor out/<id>.nbt --name <anchor> --pos X,Y,Z --facing <dir> \
                   --role entry          # ...and --no-role takes one off
```

An unknown term is refused where it is typed, naming the vocabulary. Omitting
`--role` on a later edit keeps the role the anchor already has: moving a cell is
not a statement that the piece stopped being the way in.

A tiled zone has no `out/<id>.nbt` at all — its blocks are the
`out/<id>.x<i>y<j>z<k>.nbt` files and `out/<id>.json` is the manifest — so on such
a zone every line above names `out/<id>.json`, for the reason spelled out three
paragraphs down. `socket` is the exception: a socket is carved into one tile's
bytes, so it is the one step a tiled zone does not have.

`audit` is the gate that runs on the bytes rather than on the expansion:
hard-forbidden blocks (`DW0731`), blocks the pinned version does not have
(`DW0733`), block states that omit a property carrying the block's shape
(`DW0735`), and template entities that are not item holders (`DW0730`). A
grammar prefab passes it by
construction for both block checks — the export refuses an unknown state and an
under-specified shape alike — but a *hand-built* or ingested piece does not, so
`audit` is where those classes are caught for everything else.

`audit` also opens the spatial contract's **second door**, and says what it did
with it. A piece whose document declares a contract is judged against its own
bytes by the checker `delvec grammar expand` runs, and a disagreement is `DW0782`.
The door judges the piece sealed exactly when its writer did: the place kind is
derived from the layout graph of every campaign under the library's sibling
`campaigns/` whose `detail-plan` places the piece (by `prefab_id`, the document's
file name corroborating it), sealed only when at least one does and every one
places it at a `reached: false` node. A piece some campaign places elsewhere is
judged reached. A piece no campaign places is judged **unseated**, a bare piece:
whether a body enters it or stands in it is the place's question, so no way in is
demanded or forbidden, and an entry or floor obligation that binds nothing is
stated rather than refused; floor it has is still owed a declaration. A campaign
whose `detail-plan.json` or `layout-graph.json` does not parse under this engine
places nothing and is named as unread. The piece's own document is never asked;
the first contract enumeration line states the kind and the rows it came from,
and the report's `contract.owners` / `contract.sealed` carry its binding.
A door that did not open is `DW0783` and never a silence: it names what it
therefore did not examine, and it refuses (exit 1) rather than reporting a pass
when the document does not parse, or when the document declares no contract while
its own anchors still carry the `resolves_to` an exporter writes only out of one —
a dropped declaration, not an absent one. The report says which case it was, as
`contract.state`, with the door's binding counts beside it.

A zone past the 48-per-axis cap hands its **manifest** to `audit` and `lighting`
instead of an `.nbt`; both reassemble the tiles and answer about the whole
building, and so does the second door — a manifest's contract and anchors are
zone-relative, so a composed zone is judged as one building. Handing either one
tile is `DW0739`, and so is handing it a tile that has been copied away from its
manifest.

**What a piece may hold of redstone.** Every command that writes or admits a
piece's `.nbt` — `audit`, `socket`, `resolve-jigsaw`, `grammar expand`,
`detail`, `sculpt`, `schem convert` — judges the piece's own blocks by the rule
the build judges a world by (`DW1047`, `compiler.md`, *No signal changes a
block*): no block that can originate a signal stands where its power reaches a
block that reads one. A piece may hold a source with no reader in its reach (a
lever a story trigger reads, a redstone torch that is a light), a
reader with no source in its reach (a door, a trapdoor, a dispenser, a lamp),
and a line of dust at rest (`power=0`), which emits nothing and is a marking on
a floor. A pair in reach is refused at the door, naming both cells and how the
power travels, and no `.nbt` is written; the repair is to move one of the two,
or to keep both and give the entry a trigger whose effect writes the exit. The
command prints its `DW1047 binding:` line before the verdict.

**Where a socket goes.** `--pos` is the **jigsaw cell: the bottom-centre of the
opening, standing in the wall plane.** The `--opening w,h` is built from it —
the width is centred on that cell, the height climbs from it — so on a doorway
whose lowest walkable course is `y` and whose opening spans cells `c1..c2` across
the wall, `--pos` is `y` at the middle of that span, on the face's own plane
(`x=0` for a west face, `z=0` for a north face). `--facing` is the direction
**out** of the piece. A `--pos` outside the structure is refused; one that is
merely in the wrong place is not, so read it off the piece rather than recall it.
Where the piece declares a spatial contract, the metadata written beside it
carries every exterior face's opening as a `from`/`to` cell pair
(`spatial_contract.faces[]`) — the expand report and `audit` name that face's
direction and its cell **count**, never its span. Where it declares none, a
`mark` whose scope is the mouth itself (§3) records that cell in `anchors`.

`--name` and `--target` are the jigsaw's own name and the name it seeks; a pair
of pieces mate when one's `--name` is the other's `--target`. `--pool` is the
`prefab_pool` the far side is drawn from. They are strings the campaign also
uses, so pick them with the campaign in hand.

**The socket leaves a `minecraft:jigsaw` block in the doorway, and that is
correct.** It carries `final_state: minecraft:air`, so the world replaces it with
air the moment the piece is placed — the doorway a body walks through is clear.
What changes is the *bytes*, and tools that read them say so: `audit` re-run
after carving reports one fewer cell on that exterior face (a 9-cell face reads
as 8) and `minecraft:jigsaw` joins the audited palette. Both are the marker being
counted, not a blocked door, and the verdict stays `pass`.

`lighting --write` is a **static** estimate, not a live probe; it says so in the
metadata it writes. It measures and records; it judges nothing. Light is checked
on the whole world and on each region once the piece is seated (`DW0210`), never
on a prefab, because whether a surface is walked is decided by the place it is
seated in.

The minimum is taken over the **floor a body can walk to from a ground-level
entrance**, and the report states how many cells that was, out of how many are
standable in the region box. That filter is what makes the number readable: the
region box also holds the sealed voids between a vault and its roof, which no
lantern reaches and no player ever stands in.

**Which sky the piece is measured under is read off its own `spatial_contract`.**
A piece declaring no contract, or one declaring any space `open` or `open_top`,
is measured standing in open air, so sky light reaches under a roof from the
side — which is why an open-air piece measures like any other, and why a `dark`
profile on a colonnade is about the hour rather than about the openings. There
the profile is taken at a clear night, the darkest sky the engine models, and the
daylight minimum is printed beside it.

A piece whose contract declares **every** space `enclosed` is measured with no
sky at all, and both figures are that one. That is the piece a `detail-plan` row
binds: it stands inside the box a site plan gave it, under a roof the whole owns,
and never meets the sky — so a `lit` taken off the night sky floor would be true
of nowhere it can stand. Such a piece with no emitter in it reads `dark` here;
the build's `DW0210` is what judges it, in the place it is seated. The report
names the sky it used and why, in `assumed_sky`, and the written `method` says
it again.

A binding of zero is `DW0752` and fails the step — carve the
sockets before probing a piece whose only way in is one. `--write` without metadata beside the
piece is `DW0753`: the measurement still prints, but nothing is written, because
a manufactured `spdx: UNKNOWN` skeleton is worse than an error.

Each of these steps owns one block of the metadata — `socket` the connectors,
`anchor` the anchors, `lighting` the lighting — and leaves the rest of the
document exactly as it found it, provenance row included. Run them in any order,
as many times as the piece needs.

## 8. Where the files go

Generated `.nbt` + metadata live in the **content repo**
(`campaigns/prefabs/`), never in this one (ADR-0007). The grammar **program**
is the artifact of record and lives beside the campaign that uses it; the
`.nbt` is a snapshot of one expansion of it, and its metadata carries the
program hash and seed that regenerate **the bytes as expanded** — the `.nbt` §4
wrote, before §7 (ADR-0006 — verified: same inputs twice gives byte-identical
`.nbt` and metadata).

**§7's `socket` is the one step that edits the blocks**, so on a piece that
carries a socket — every piece that enters a `prefab_pool` — re-expanding from
the recorded row reproduces the pre-socket `.nbt` and not the shipped one.
`lighting --write` and `anchor` write metadata only and leave the bytes alone.
The row is a claim about the expansion, which is what makes it worth recording:
it says the *geometry* came from that program at that seed, and the admission
edits on top of it are the ones the procedure prescribes.

The inputs are `license.generated_by { generator, program, program_hash, seed,
region, params?, roles? }` — a **machine-readable** row, not only the prose
`provenance` sentence beside it. A shipped prefab carries it through every step
above, so a tool can answer "what regenerates this file" without a human reading
the sentence. The one prefab that legitimately has no row is one nothing can
regenerate: an ingested community build, or a hand-edited piece.

**Every input, or the row is worse than none.** `region` is there because the
same program at the same seed over a different box is a different building;
`params` and `roles` are the `--param` and `--role` overrides, which reach the
bytes by mutating the program and would otherwise leave no trace of themselves.
`program_hash` is taken over the program **as expanded** — the named document
with those overrides already applied — so it is the checksum of the reproduction
rather than a second statement of it: apply the two maps to the named document
and this is the hash you must get. Both maps are omitted from the document when
the program was expanded exactly as written.

## 9. The metadata document

A prefab is a **pair** of files: `<id>.nbt` and `<id>.json` beside it. The JSON
is the document below, and it has exactly one definition —
`delvewright_dsl::prefab` (`crates/dsl/src/prefab.rs`). Every producer and every
reader uses that type; nothing declares a local copy of the shape.

It lives in the DSL crate because `delvec` is published to crates.io and may only
depend on published crates, so that is the one crate every reader can reach.
`delvec::schem::prefab` re-exports it under the path the asset-pipeline tools
use.

### Fields

| Key | Required | What it is |
| --- | --- | --- |
| `prefab_id` | yes | `prefab/<id>` — the id a campaign binds. |
| `structure` | one of the two | `{file, id, size[3], data_version, generator?}` — the `.nbt` half, for a piece whose blocks fit one template. Exactly one of `structure` and `structure_set` is present. |
| `structure_set` | one of the two | The tile set, for a zone past the 48-per-axis cap: several `.nbt` files plus this manifest. Packaging, not authoring — everything else in the document means what it means for a single template. |
| `anchors` | no (`{}`) | Named places, keyed by DSL anchor name. |
| `connectors` | no (`[]`) | Jigsaw sockets `{name, target, local_pos[3], facing, opening[2], joint}`. |
| `lighting` | no | `{profile, measured_min_light?, measured?, rationale?, method?}`. |
| `license` | no | `{source, spdx, note, provenance, generated_by?}`. |
| `walk_y` | no (owed where seated) | Local y of the piece's own walk plane — the cell a body's feet occupy on its principal floor (spec-0060 §4). An area's origin is derived from it on a horizon whose datum is a walk plane. It has no default; a piece a campaign seats without one is `DW0886`. A measurement, written by the generator or by `delvec prefab planes --write`, never typed. |
| `waterline_y` | no | Local y of the piece's top authored water block. `DW0887` asks whether the bytes bear it out; `DW0344` asks whether the placement honours it in a world whose horizon's `base` is `ocean`. Absent for a piece that authors no sea. |
| `shown_faces` | no (`[]`) | The sides the player is meant to see, as local side names (`east` `west` `up` `down` `south` `north`) that turn with the placement. Absent means no side is shown — the strict answer for a piece authored to be buried; `DW0885` reads it. |
| `spatial_contract` | no | The piece's declared spaces, out-of-walk regions, edges and faces (ADR-0020). |

An **anchor** is `{pos?, facing?, role?, region?, block?, resolves_to?,
dispenser?, trigger_block?, note?}` — one object class covering a point, a gate
region and a trap's hardware, each writing only the keys it means.
`trigger_block` is the block the party sees spring in the anchor's cell — a
pressure plate, a tripwire, a trapped chest. `dispenser` is the cell of the
dispenser a trap's `dispense` effect fires from: a dispenser facing the lane,
joined to nothing. The engine loads it and fires it by command each time the
trap's detector fires, so the piece carries no dust, repeater or torch between
the trigger and the dispenser; the build refuses an effect whose anchor names
no `dispenser` or whose cell holds none (`DW1167`), and one whose dispenser
faces a cell a body cannot pass through (`DW1166`).
`note` is one line of prose about the place, for whoever opens the document; no
reader acts on it, and a piece that says what each of its anchors is for can be
reviewed without the campaign that binds them in hand.
`resolves_to` is which element of the piece's own contract the anchor lands in —
`space:`, `no_body:`, `via:`, `bar:` or `way:` and the element's name, or
`holder:<family>` (`container`, `frame`, `stand`) for an anchor on the item
holder at a cell no declared element holds — resolved by whoever wrote the
document, never by the reader.

`role` is **what the anchor is for**, from a closed vocabulary the compiler owns,
and a term it does not know is refused by name (`DW0346`). There are two terms:

- `entry` — the cell a body arrives at when it enters the area this piece is
  placed in. A campaign addresses every other anchor by name; this is the one the
  compiler has to find, so the piece that owns the cell says so. **The piece a
  party arrives in declares it**, one anchor per area (`DW0804` refuses a second),
  and in a `prefab_pool` that is the piece the layout is seeded from. A world
  where nothing declares it is `DW0345`.
- `furniture` — blocks a body stands beside and is never walked onto: a laid
  table, an altar, a counter, a bed (spec-0065). The anchor carries a `region`
  over the furniture's **own blocks** — the legs and the top, not the air above
  them — and no `pos` is needed; it is still a named place a campaign can address
  (a `set-block` on it, a camera framing it), resolving to its region's `from`
  cell when a point is asked of it. No route, walked leg, snap, flood, wave seat or
  exported waypoint stands a body on a solid cell of it; a body *posted* there
  stands there. As many per piece as it has furniture. `DW0888` refuses the role
  with no region, a region holding no solid block, and a region no standable cell
  of the piece rests on. A generator writes the anchor beside the blocks it lays;
  a hand-built piece takes `delvec prefab anchor --role furniture --region
  x1,y1,z1:x2,y2,z2`.

An anchor's **name** says nothing about this. Renaming an anchor makes it no more
the entry than leaving it alone does — a generated zone could not spell a reserved
name anyway (every key it exports is `anchor/<stem>`), which is the whole reason
the role exists. Write the role where the producer writes the anchor: on the
`mark` (§7, `grammar.md` §2b), or with `delvec prefab anchor --role entry`.

A **gate anchor** — the thing `close-gate`, `open-gate`, a `shortcut` and a
`timed-gate` fill and clear — is declared either way and reads the same. Write
`region` plus `block` on the anchor, or let a `resolves_to` of `bar:<region>`
name the bar in the piece's own spatial contract, which already carries the cells
and the block; an exporter writes the second form, so a piece that declares a
contract needs nothing else. Both go through one reader, so the two cannot come
apart. Three things are refused rather than guessed at: an anchor carrying both
forms where they disagree, a `bar:` naming no bar the contract declares, and a
bar whose boxes do not fill their own bounding box — a gate is a single box to
everything that consumes one, and widening a scattered bar to its bounding box
would fill or delete cells the contract never called bar. Declare such a bar as
one box, or as boxes that tile one.

A gate-anchor name is unique **per area**. Two of a campaign's areas providing
one gate-anchor name is `DW0857`: the compiler resolves a gate anchor by name
across every area and takes the first match, so nothing an author can see says
which building the verb addresses. Pool members inside one area may share a name
freely — that is what a pool is.

The **spatial contract** is `{entry, spaces, no_body, edges, faces,
no_body_majority_ack?}`, every box an inclusive `{from, to}` cell range in the
coordinates of the building this document describes — the template's own cells
where the document carries a `structure`, the assembled zone's where it carries a
`structure_set`. A region may therefore straddle a tiling seam, and is judged
over the reassembled zone rather than over the tile that holds part of it. An
`edges` entry is `{a, b, class, rise?, via?, bar?, way?}`,
and the two optional regions on it are what content addresses:

- `bar` — `{region, boxes, block}` — what stands in a `barred` edge.
- `way` — `{opens, region, boxes, role?, block}` — a traversal edge that is
  **severed as built and opened by content**. `opens` is `laid` (the cells are
  empty in the `.nbt` and opening fills them with `block`) or `cleared` (they
  stand in `block` and opening voids them). `block` is a full block state,
  properties included, and is the one authority for what an opening writes;
  `role` is the producer's own name for it and is omitted by a producer with no
  palette. A `laid` way is the one case where the metadata names cells the bytes
  deliberately do not hold.

A piece declares one or the other on an edge, never both: `barred` and
`walk` + `way {cleared}` are two spellings of one claim, and a document that
writes both is refused.

`lighting.profile` is one of `unmeasured` | `lit` | `dim` | `dark`. The three
measured profiles must carry both `measured_min_light` and `measured`;
`unmeasured` must carry neither — a claim and its absence cannot both be true.
This is the same type the compiler validates a campaign's lighting claims with,
so a probe result that will not survive the compiler is refused where it is
written.

### Reading is total, writing preserves

Every field a producer may legitimately omit is optional, and an absent optional
is **omitted, never `null`** — so a legacy piece still loads, and a piece nothing
has probed does not have to invent a measurement. Field order on write is the
order of the table above, which is the order the checked-in prefab library already uses.

A key the reading version does not model is **kept** and written back out. That
matters because these files are read-modify-written: `delvec prefab socket` edits
`connectors`, `lighting` edits `lighting`, `anchor` edits the place fields
(`pos`, `facing`, `region`, `block`) and the `role` of the one anchor it names,
and `planes` edits `walk_y` and `waterline_y`; each leaves
the rest of the document as it found it. A type that models fewer fields than the
document has deletes the rest on the way out, silently, while every test it has
passes.

The depth matters as much as the breadth. A step that owned "`anchors`" would be
licensed to replace an anchor whole, which deletes the `dispenser` cell and
`trigger_block` a trap's hardware lives on, the `resolves_to` the exporter
derived from the piece's own contract, and any anchor key the tool does not
model — none of which the operator typed and all of which is the anchor's.
`crates/delvec/tests/it/prefab_metadata_preservation.rs` holds every step to the paths it
declares, on a real export carrying each field at risk, and refuses to classify
a subcommand it has never been told about.

### `deny_unknown_fields`: where it belongs and where it does not

- **Campaign stage documents keep it.** They are authored against a versioned
  schema, a typo there is exactly the bug it catches, and forward compatibility
  is the `dsl_version` fence's job.
- **This document does not have it, on any struct.** Every reader of a prefab is
  a *consumer*, not the document's owner, and a new key here is either a typo or
  a prefab library newer than the engine reading it. The parse keeps every key,
  so the metadata steps below preserve it.
- **Unknown keys are refused by name**: `delvec` raises `DW0543`, of the validity
  kind, naming every key it does not model, at the document root and per anchor,
  and saying the two things it can be — a library newer than this engine
  (upgrade `delvec`) or a misspelling. The build stops on it.

Capture is at those same two levels — the document root and each anchor — which
are where this document has grown every time (`waterline_y`, `spatial_contract`;
`resolves_to`, `dispenser`, `trigger_block`). A key added *inside* a connector,
a licence block or a spatial contract is accepted and ignored, not preserved.

**The `lighting` block is the one exception, and it is a known cost.** Its type
is the DSL's own `Lighting`, which is a closed schema because its job is a rule
about *values*: a measured profile must carry its measurement and an
`unmeasured` one must not, and a misspelled measurement key there is a claim
quietly becoming its own absence. The price is that a key added inside
`lighting` — and only there — is still a hard parse failure (`DW0346`) for an
older engine. Adding one is therefore a `dsl_version` matter, not a metadata
edit.

### Who reads it

| Reader | Uses |
| --- | --- |
| `delvec` (`compiler::registry`) | the whole document; consumes anchors, connectors, lighting, `waterline_y`, `spatial_contract.faces` |
| `delvec prefab` | the whole document, read-modify-write |
| `delvec grammar` | writes it (single template) and the tile-set manifest (several) |
| `delvec render` | a narrow view — `anchors`, `connectors`, `lighting` — built from the document's own leaf types, because it must also read a tile-set manifest, which names `structure_set` instead of `structure` |
| `delvec::schem::split` | one key, `structure_set`, to tell the two shapes apart |
| `gallery/prefab-generator` | writes it, serialize-only (its own workspace, outside the engine's; it never reads a prefab back) |

## 10. Hand-written Rust generators

A new piece is a grammar program. The one hand-written Rust generator the
engine runs is the gallery's, `gallery/prefab-generator` (its own workspace) —
it builds the gallery, which owes an element for every engine surface. The
generators that wrote the shipped library's tilesets are kept in the content
repository beside the library, at `prefabs/generators/<name>/` there, as
provenance records (ADR-0018 §6): never built, never a gate. Running the
gallery's is `cargo run --release --manifest-path
gallery/prefab-generator/Cargo.toml -- <build-dir>` (`tools/ci/gallery-prefabs.py`
runs it), and every piece it emits goes through
`gallery/prefab-generator/src/prefab_invariants/invariants.rs` — including the
block-registry check, so the `DW0733` class is refused at that emitter too.

`gallery/prefab-generator/src/prefab_invariants/connections.rs` runs at the same emitter, just before those gates.
It fills the shape-carrying properties a state leaves unwritten — connections
for a fence, wall, pane or bars; absent faces for a vine or a lichen — from the
piece's own neighbours, by vanilla's rule, and never overwrites a value the
generator wrote. The `DW0735` verdict and a vine/lichen attachment check are
emitter post-conditions there, so a generator cannot write a disconnected
grille and wait for admission to notice.

The derivation asks each neighbour whether it presents a full face, and a
**stair** answers from its own `shape`: a straight stair is full on the side it
faces, a corner stair is refused outright because its second quarter moves which
faces are full. So a stair that writes no `shape` has no answer to give, and a
fence, wall or bars beside it stops the generator with a red naming the cell
rather than guessing. This is narrower than the `stair-shape` gate above, where a
stair writing no `shape` makes no claim and nothing disagrees with it: that gate
judges a claim, this one needs a fact. A stair standing alone may still say
nothing; a stair standing next to something that joins must say what it is.

A fence gate in a run of fencing takes its `facing` from the run, not from
taste. A gate is joinable only across `facing.getClockWise()`, so a gate whose
`facing` lies *along* its rail spans the perpendicular axis, joins neither
neighbour, and opens a permanent gap. Read the axis the rail runs along at the
gate's cell and pick a `facing` perpendicular to it; where both work, the one a
player walking in from the approach side would place is the one to write.

A regeneration replaces the `.nbt` only. The `.json` beside it is the document
of record and several carry anchors no generator models, so rewriting one to
pick up a `.nbt` change deletes campaign content; regenerate metadata only when
the generator is what changed it.
