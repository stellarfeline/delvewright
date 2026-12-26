# Vendored Minecraft 1.21.11 data — provenance

These files pin the game data the compiler validates against (ADR-0009 = MC
1.21.11, ADR-0011 = vendored command tree + item registry). They change only if
ADR-0009's revisit triggers fire.

**The block tables and the entity-type tags live in `crates/dsl/data/`**, and
this file is their provenance too — one record for one pinned game version,
rather than a second copy that can fall a version behind. `blocks-1.21.11.json`,
`blockstate-shape-props-1.21.11.json` and `block-defaults-1.21.11.json` sit
beside the module that reads them (`delvewright_dsl::blocks`, re-exported as
`delvec::schem::blocks`): a module can only `include_str!` a file its own crate
ships, and that module is the format's — read by the engine, the CPU render
surface included, and read by the prefab generators through their dependency on
it.
`entity-tags-1.21.11.json` sits there for the sibling reason:
both validation tiers ask which entity types do X, and the DSL crate cannot
`include_str!` a file it does not ship. `particles-1.21.11.json` sits there for the
same reason: the `particle` verb's id is refused in `dsl::validate` (`DW0941`). Every reproduce command below names the
path it writes.

## Route taken

Mojang's official data generator was **not** run locally: it requires Java 21 and
only Java 17 was available on the build host (`java -version` →
`openjdk 17.0.20`). Per spec-0002 task guidance, the fallback route was used:
the 1.21.11 **summary** was fetched from the community-maintained
[`misode/mcmeta`](https://github.com/misode/mcmeta) repository, which republishes
Mojang's generated reports verbatim per version.

`misode/mcmeta` is a mirror of Mojang's own generated data (produced by the same
`--reports` generator), so the item registry and command tree here are Mojang's,
not third-party reconstructions.

## Sources

- Repo: `https://github.com/misode/mcmeta`
- Ref: tag `1.21.11-summary` @ commit `c976eb3b2cfcb9f205171527dec46b266afa3ac9`
- Retrieved: 2026-07-30
- `version.json` confirms: `id 1.21.11`, `data_version 4671`,
  `data_pack_version 94` (minor `1`) — i.e. pack format 94.1.

### Downloaded source files (checksums as fetched)

| Source URL (raw.githubusercontent.com/misode/mcmeta/1.21.11-summary/…) | SHA-256 |
|---|---|
| `registries/data.min.json` | `7efb184902cfef62b431bc9826ebcbcde2c23746e5624326ffcf922e15cf28f9` |
| `commands/data.min.json`    | `f2477dfadbeff5707dce1083f90d5dc88f9130bf860ac1c134ffc1de1982b7f6` |
| `item_components/data.min.json` | `51b191e13f86813ca02f1498942e5bc235947edb71eb8105a78401670b3665c4` |
| `data/damage_type/data.min.json` | `0ce7edc377446ecddfd1c3b74b32e2dc3b248edc4035275134fb821e98a6c7ad` |
| `data/tag/damage_type/data.min.json` | `794ce6343293660b5f32d6a78f7a374623bb785d18dfc5ce3cbdeb3093b0161d` |
| `data/tag/entity_type/data.min.json` | `5523f45b7ddb178cd9f8bbe998458cc070910a74bc6c551a37b9279f5d73f844` |
| `data/tag/block/data.min.json` | `ff73a0c7f08cb8276a48daa39c104a34d79f0aebd872b37de9c9dc137d49082f` |
| `data/recipe/data.min.json` | `811e914cf45fc801146103442811285342327a6bb2f46641a58120a131e31918` |
| `version.json`              | `be02c05f3cce0e39a4ae855c01b3dda2f572078d575f4b6b2fd824cc8a137d62` |

## Vendored files (derived, committed here)

- **`blocks-1.21.11.json`** — every 1.21.11 **block** with every property and its
  legal values, from `blocks/data.min.json` of the same summary (source SHA-256
  `178a12096f59f863758a6c685e5eb6de38721b376a30a30383e171d0799f3ee7`, retrieved
  2026-08-11). 1166 blocks, namespaced and sorted. The source's second element —
  the default state — is deliberately dropped: a validator needs to know which
  properties and values are legal, and a second copy of information nothing reads
  is a second thing that can go stale.
  **Why it exists**: the repo checked every emitted *command* against a pinned
  command tree and every item id against a pinned item registry, and checked an
  emitted **block** against nothing. `minecraft:chain` was renamed
  `minecraft:iron_chain` in 1.21.11 and kept being emitted; a structure template
  loads an unknown block as AIR, so the piece ships with the feature silently
  missing. Consumed by `delvec::schem::blocks` (the grammar export and
  `delvec prefab audit`'s `DW0733`) and by `gallery/prefab-generator/src/prefab_invariants/invariants.rs` +
  `gallery/prefab-generator/src/prefab_invariants/connections.rs` (the gallery's generator's piece invariants).
  `DW0193` (every DSL block-id site) validates against this registry
  (`dsl::registry::VendoredBlockRegistry`).
  **Reproduce it**: `python3 tools/maintenance/extract-block-registry.py
  <blocks/data.min.json> crates/dsl/data/blocks-1.21.11.json`. The script
  pins and checks the source SHA-256 and the block count.

- **`blockstate-shape-props-1.21.11.json`** — per block, the properties named by
  `multipart` selectors in the block's own blockstate definition
  (`assets/minecraft/blockstates/<block>.json`, 1.21.11 client jar). 95 blocks.
  This is the **shape-carrying** property class `DW0735` fires on: a `variants`
  property the state omits picks one complete model (benign — the default is
  what the author meant), while a `multipart` property *assembles* the model,
  so an omitted connection property drops geometry — a `cobblestone_wall` with
  none written places as an isolated post, silently, in 20 of the 36 library
  prefabs when first measured (2026-08-14). The class is derived from Mojang's
  own blockstate definitions, never a hand-kept id list (CLAUDE.md: a
  capability belongs to the object class).
  Like the font metrics below, the client jar is EULA-bound and never
  committed; what is committed is the derived table of property names.
  **Reproduce it**: `python3 tools/maintenance/extract-shape-properties.py
  <minecraft-1.21.11-client.jar> crates/dsl/data/blockstate-shape-props-1.21.11.json`.
  The script pins the jar's `version.json` to `1.21.11` / DataVersion 4671 and
  cross-checks every derived property against `blocks-1.21.11.json` — a
  selector naming a property the registry does not define is a refusal.
  Consumed by `delvec::schem::blocks` (`shape_carrying` /
  `omitted_shape_carrying`), which serves `delvec prefab audit` and the grammar
  back end's `shape-complete` gate + export refusal, and by
  `gallery/prefab-generator/src/prefab_invariants/connections.rs`, which fills the properties this table names from the
  piece's own neighbours before a generator writes its bytes.

- **`block-appearance-1.21.11.json`** — how every 1.21.11 block **looks**: its
  alpha-weighted mean texture colour, its **roughness** (the standard deviation
  of that texture's brightness as a fraction of its own mean, one byte, so a
  wall reads as its material and not as a paint swatch), its mean alpha, and the
  union of its model elements, at its default state, with `minecraft:plains`
  tints. 1161 entries — the registry's 1166 less the 5 air-like states, which
  are absence rather than appearance — and 0 the derivation could not resolve.
  **Every value here is a scalar statistic about an image, and the file carries
  no spatial layout of any texture**: a mean, a standard deviation, a mean alpha
  and a bounding box, each one number or a handful, none of them saying which
  pixel is bright or where an edge falls. No arrangement, no downsampling, no
  thumbnail — nothing from which any part of a texture can be recovered. That is
  what makes it committable when the jar is not (ADR-0013, CLAUDE.md forbidden
  zones), the same footing the font metrics and the shape-carrying property
  table stand on, and it is why the blocking chart makes its own positional
  pattern and takes only the AMPLITUDE from here.
  **Why it exists**: what a block looks like is the client jar's answer, and the
  jar is EULA-bound and never committed — the same rule as the shape-carrying
  property table above and the font metrics below. This file carries that answer
  to every machine without one, so the blocking chart (`delvec blocking-chart`)
  and the GPU path paint from one derivation rather than holding two opinions
  about a question with one answer. Consumed by
  `delvec::compiler::blocking::block_color`. Its one
  derivation is `delvec::compiler::view::blockcolor::Deriver`, which resolves a
  blockstate to its model chain and its textures as the client does and which the
  interactive viewer runs live against a jar.
  **Reproduce it**: `python3 tools/maintenance/refresh-block-appearance.py
  <minecraft-1.21.11-client.jar>`, at a pin bump or when the derivation changes.
  It re-derives the table (`cargo run -p delvec --example
  derive-block-appearance`, which calls the one derivation rather than owning a
  second) and then **proves the result against the same jar**: the jar-gated
  half of
  `crates/delvec/tests/it/preview_palette.rs` re-derives every entry and compares,
  and the command fails if any differs. That comparison runs here and nowhere
  else, because the one occasion a jar is in hand is the occasion this file
  changes. The derivation is an example rather than a `delvec` subcommand because
  `delvec` is what an authoring session runs: a flag on it is author-facing
  surface owing a demo level, and a creator never holds this file. The derivation refuses an asset source whose `version.json` does not
  declare `1.21.11`, enumerates the registry rather than any list of its own, and
  writes canonical JSON; two runs of one jar give the same bytes.
  **What holds it between pin bumps**, with no jar and therefore in CI: the file
  records the version its source declared (`mc_version`), and
  `preview_palette.rs` holds that to the engine's own pin and holds the key set
  to `blocks-1.21.11.json`. A commit that moves ADR-0009's pin without running
  the command above is red.

- **`block-defaults-1.21.11.json`** — every 1.21.11 block's **default state**: the
  value the game resolves each unwritten property to. Same source and same pinned
  SHA-256 as `blocks-1.21.11.json`; that file keeps the source entry's first
  element (legal values), this one keeps the second. 1166 blocks, 777 of them with
  at least one property, namespaced and sorted.
  **Why it exists**: a structure template's palette may leave properties out.
  Vanilla fills them from the default state on load, so the file is legal and the
  running server places the right block — and every reader that is not a running
  server has to work it out. Guessing is not close: a bare
  `minecraft:cobblestone_wall` is a wall POST (`up=true`, every side `none`),
  while "the first legal value" gives `up=false` and `east=low`, which is a
  different block, and a review page that guessed drew a solid cube where a wall
  post stands. Distinct from `blockstate-shape-props-1.21.11.json`, which says
  WHICH properties the model is assembled from: this says what each of them means
  when it is not written. Consumed by `delvec::schem::blocks`
  (`default_state` / `unwritten`) and through it by the prefab review page.
  **Reproduce it**: `python3 tools/maintenance/extract-block-defaults.py
  <blocks/data.min.json> crates/dsl/data/block-defaults-1.21.11.json`. The
  script pins and checks the source SHA-256 and the block count, and refuses a
  default that is not one of its own property's legal values.

- **`collision-tops-1.21.11.tsv`** (in `crates/dsl/data/`) — the vertical extent
  of every 1.21.11 blockstate's **collision box**: the bottom and top, in
  sixteenths above the cell floor (`-` for an empty box), of what the game's own
  `BlockState.getCollisionShape(EmptyBlockGetter.INSTANCE, BlockPos.ZERO)` returns
  inside the pinned server jar (`versions.toml` `[minecraft]`
  `server_jar_sha256` `f83b8e09…1726`; server mappings sha1
  `5621e9253f05fd57872bbe7f8ddf5f9a7d525955`, both recorded in the file's
  header). 29,671 states collapse onto the properties that move the extent: 5,724
  rows, each naming only those properties. A bound that is not a whole sixteenth
  (a chain's 6.5) is written as a reduced fraction, never rounded.
  **Why it exists**: where a body standing on a partial block has its feet is
  the block's collision top, and the nav model used to treat every block it had
  no hand-written height for as a full cube — so a body on an upward dripstone
  tip stood a course above where vanilla puts it (0.6875 into the tip's cell),
  and a killing volume in the tip course was reached by no body. Consumed by
  `delvewright_dsl::blockshape::measured_collision`, which gives every block no
  hand rule names its measured floor height when the box rests on the cell floor
  and tops out at 8–15/16, and by
  `blockshape::tests::every_height_is_the_jars_or_the_full_cube_default`, which
  holds every hand-written height against it.
  **Reproduce it**: `python3 tools/maintenance/dump-collision-tops.py [--check]
  [--work DIR]` (JDK ≥ 21 on `PATH`, network for the mappings). It refuses a jar
  whose sha256 is not the pin, resolves every class and member from the mappings
  (`tools/maintenance/collision/CollisionTopDump.java` names none), asserts the
  dumper's state count equals the rows' coverage, and `--check` diffs against the
  committed file; two runs of one jar give the same bytes.

- **`outline-shapes-1.21.11.tsv`** (in `crates/dsl/data/`) — the **outline**
  of every 1.21.11 blockstate: the boxes, in sixteenths from the cell's minimum
  corner (`-` for an empty shape), of what the game's own
  `BlockState.getShape(EmptyBlockGetter.INSTANCE, BlockPos.ZERO)` returns inside
  the pinned server jar, read box by box (`VoxelShape.toAabbs()`), sorted (same
  jar sha256 and mappings sha1 as the collision table, both recorded in the
  file's header). 29,671 states collapse onto the properties that move the
  outline: 11,025 rows. An outline is not a collision shape: a lever and every
  button carry `-` in the collision table and a real box here, and a door's
  outline is its leaf open or shut. `structure_void` has an outline (a
  six-sixteenth cube); air, the fluids and `light` have none; four blocks
  (bamboo, the lectern, the piston head, the pitcher crop) reach outside their
  cell.
  **Why it exists**: a click box is fitted to the outline of the block it stands
  over, so the crosshair meets the box before the block from every eye outside
  it (spec-0117 §3a, `DW1013`). Consumed by
  `delvewright_dsl::blockshape::outline` / `has_outline`, which
  `compiler::clickbox::ClickBox::fitted_to`, `DW1013` and `DW1059` read.
  **Cross-checked** against the constants the pinned jar's `<clinit>`s and
  `makeShapes` bodies build the lever, the button, the bell, the door, the
  trapdoor, the fence gate, the campfire and the chest from (spec-0117 §2b) by
  `blockshape::tests::the_*_outline_is_the_bytecodes`, which rebuild each shape
  from those constants and compare covered sixteenths.
  **Reproduce it**: `python3 tools/maintenance/dump-outline-shapes.py [--check]
  [--work DIR]` (JDK ≥ 21 on `PATH`, network for the mappings). Its pin, fetch,
  mapping and collapse steps are `dump-collision-tops.py`'s own, imported;
  `tools/maintenance/outline/OutlineShapeDump.java` names no obfuscated member;
  the dumper's state count must equal the rows' coverage; two runs of one jar
  give the same bytes.

- **`faces-1.21.11.tsv`** (in `crates/dsl/data/`) — which of every 1.21.11
  blockstate's six faces are **full**, asked two ways inside the pinned server
  jar (same jar sha256 and mappings sha1 as the collision table, both recorded in
  the file's header): `sturdy` is the game's own
  `BlockState.isFaceSturdy(EmptyBlockGetter.INSTANCE, BlockPos.ZERO, face)`
  (`SupportType.FULL`: the support shape's face is the whole square), and `full`
  is `Block.isFaceFull(getCollisionShape(...), face)`. 29,671 states collapse
  onto the properties that move either answer: 4,256 rows.
  **Why it exists**: a block that hangs on another stays only while the face it
  hangs on is full (spec-0099). A ladder asks `sturdy` of the block behind it, a
  weeping, twisting or cave vine of the block it grows from, and a vine accepts
  either — so leaves, whose support shape is empty and whose collision is a full
  cube, hold a vine and not a ladder. A vertical extent cannot answer that, and a
  rule written from block names would. Consumed by
  `delvewright_dsl::blockshape::face_is_sturdy` / `face_is_full`, which the
  compiler's climb model reads to decide which climbables the world keeps.
  **Reproduce it**: `python3 tools/maintenance/dump-faces.py [--check] [--work
  DIR]` (JDK ≥ 21 on `PATH`, network for the mappings). Its pin, fetch, mapping
  and collapse steps are `dump-collision-tops.py`'s own, imported;
  `tools/maintenance/collision/FaceDump.java` names no obfuscated member; the
  dumper's state count must equal the rows' coverage.

- **`occlusion-1.21.11.tsv`** (in `crates/dsl/data/`) — what every 1.21.11
  blockstate **hides** from the eye, asked inside the pinned server jar (same jar
  sha256 and mappings sha1 as the collision table, both recorded in the file's
  header): `hides` is the game's own `BlockState.canOcclude()` together with
  `Block.isShapeFullBlock(BlockState.getOcclusionShape())` — the renderer culls
  the face behind a block exactly then — and `solid_render` the cached
  `BlockState.isSolidRender()`, which the dumper asserts agrees with `hides` on
  every state. 29,671 states collapse onto the properties that move the answer:
  1,299 rows; 2,558 states hide.
  **Why it exists**: whether a player sees a thing is the sight question, and the
  collision class answers a different one — a grille, a pane, a fence, a wall, a
  stair, a slab, a door, a trapdoor, leaves and a campfire collide and are
  looked through (`docs/reference/sight-through-blocks.md`). Consumed by
  `delvewright_dsl::blockshape::hides`, which the nav model's `World::hides` —
  the one sight predicate of the shut-way check (spec-0118) — reads.
  **Cross-checked** against the vendored minecraft-data 3.112.0
  `data/pc/1.21.9/blocks.json` (sha256
  `d4d6a015dffbae016c126af73efa1e4604c81532a5e2e68ab9f88db2dadb3a78`): of the
  1,166 block ids both hold, the 1,101 whose every state answers alike agree
  with "light-opaque (`filterLight` 15) and not `transparent`" on every one, 0
  disagree; the 65 whose answer moves with a property (the slabs, the pistons,
  snow) are not compared by id.
  **Reproduce it**: `python3 tools/maintenance/dump-block-light.py [--check]
  [--work DIR]` (JDK ≥ 21 on `PATH`, network for the mappings), which writes the
  emission fixture and this table from one booted jar;
  `tools/maintenance/blocklight/OcclusionDump.java` names no obfuscated member;
  the collapse is `dump-collision-tops.py`'s own, imported; the dumper's state
  and hiding counts must equal the rows' coverage. Two runs of one jar give the
  same bytes.

- **`light-block-1.21.11.tsv`** (in `crates/dsl/data/`) — what every 1.21.11
  blockstate **takes from light** passing through it, asked inside the pinned
  server jar (same jar sha256 and mappings sha1 as the occlusion table, both
  recorded in the file's header): `light_block` is the game's own
  `BlockState.getLightBlock()` (15 stops light; below it light loses
  `max(1, light_block)` a step) and `shape_occludes` its
  `BlockState.useShapeForLightOcclusion()`. 29,671 states collapse onto the
  properties that move the answer: 2,064 rows; 2,559 states stop light — the
  2,558 that hide from the eye and `tinted_glass`.
  **Why it exists**: whether light passes a block is the light question, and
  neither the collision class nor the occlusion table answers it — tinted glass
  is looked through and stops light. Consumed by
  `delvewright_dsl::blockshape::light_block`, which `light::passes_light` reads
  for every block a body cannot occupy.
  **Reproduce it**: `python3 tools/maintenance/dump-block-light.py [--check]
  [--work DIR]`, which writes it from the same booted jar as the emission
  fixture and the occlusion table; `tools/maintenance/blocklight/LightBlockDump.java`
  names no obfuscated member; the collapse is `dump-collision-tops.py`'s own,
  imported; the dumper's state and stopping counts must equal the rows' coverage.

- **`dispenser-acts-1.21.11.tsv`** (in `crates/dsl/data/`) — what the game's
  dispenser does with every 1.21.11 item, one row per item of the pinned item
  registry (1,505 rows; the server jar sha256 and mappings sha1 of the collision
  table, and the pinned client jar's sha256 and its mappings' sha1, recorded in
  the file's header): `behaviour`, the class of
  `DispenserBlock.DISPENSER_REGISTRY.get(item)` when the map holds the item (166
  do) and of `DispenserBlock.getDefaultDispenseMethod(new ItemStack(item))`
  otherwise, reflected after `Bootstrap.bootStrap()`; and `form`, the entity a
  `summon` lays for the act, where one is read (3 of the 13 projectile items:
  `arrow` and `tipped_arrow` summon `minecraft:arrow`, `spectral_arrow`
  `minecraft:spectral_arrow`). The `#@` lines are the shot's numbers, each read
  from the jars: the default dispense position (`DispenserBlock.getDispensePosition(source,
  0.7, new Vec3(0, 0.1, 0))`, `ProjectileItem$DispenseConfig$Builder`), power 1.1
  and uncertainty 6.0 (its constructor), the launch and empty-fire level events
  1002 and 1001 (`ProjectileDispenseBehavior.playSound`,
  `DispenserBlock.dispenseFrom`), and what the client's
  `LevelEventHandler.levelEvent` plays for each: `block.dispenser.launch` /
  `block.dispenser.fail` on `SoundSource.BLOCKS` (`block`), volume 1.0, pitch 1.2.
  **Why it exists**: a trap's dispenser is fired by a command (spec-0146 §7), and
  the command must be the act the game's dispenser performs. Consumed by
  `delvewright_dsl::dispense` (`DW1165`) and `compiler::dispense`, which the trap
  emitter reads. Each form is a reading in the dumper's `FORMS` list, asserted
  against the jar (the item's class, the behaviour, the class declaring
  `asProjectile` and the entity class it constructs, the pickup it stores, no
  `createDispenseConfig` override in the item's chain); the entity id a form
  names is asserted on the pinned server by the PackTest `v06_trap_fire`.
  **Reproduce it**: `python3 tools/maintenance/dump-dispenser-acts.py [--check]
  [--work DIR]` (JDK ≥ 21 with `javap` on `PATH`, network for the jars and the
  mappings). Its pin, fetch and mapping steps are `dump-collision-tops.py`'s own,
  imported; the client jar is checked against `versions.toml`'s
  `client_jar_sha256`; `tools/maintenance/dispenser/DispenserActDump.java` names
  no obfuscated member; the dumper's item count must equal the rows; two runs give
  the same bytes.

- **`redstone-1.21.11.tsv`** (in `crates/dsl/data/`) — five redstone facts of
  every 1.21.11 block, one row per block id (1,166 rows over 29,671 states; same
  jar sha256 and mappings sha1 as the collision table, both recorded in the
  file's header): `conductor` (`shape` / `always` / `never`), the game's own
  `BlockState.isRedstoneConductor(EmptyBlockGetter.INSTANCE, BlockPos.ZERO)` set
  against its default `isCollisionShapeFullBlock` over every state — which the
  dumper asserts equals "all six collision faces full" on every state, so `shape`
  is read from the face table; `signal_source`, `BlockState.isSignalSource()` on
  any state; and `reads_signal`, whether the block's classes (below
  `BlockBehaviour`), its block entity's (below `BlockEntity`) or any class nested
  in them invoke one of `SignalGetter`'s seven methods on a receiver assignable to
  `SignalGetter`, read from `javap -c -p` with names and descriptors resolved from
  the mappings. 55 sources, 114 readers, 2 `always` (mud, soul sand), 56 `never`.
  Two columns are readings held against the jar (spec-0146 §2): `relay`, for a
  source that emits only what it receives, the state in which it emits nothing
  (`power=0` for `redstone_wire`, `powered=false` for `repeater`; `-` for every
  other block), from the dumper's declared `RELAYS` list, one entry per source
  class (22); and `reads_above`, a reader one of whose reading methods asks at the
  cell above it (`dispenser`, `dropper`, `piston`, `sticky_piston`), from the
  declared `READINGS` list, one entry per method that invokes a `SignalGetter`
  read (39), each with the call sequence read in its bytecode. The dumper refuses
  while a reading method or a source class has no entry, or an entry names one
  the jar no longer has.
  **Why it exists**: a sculk sensor is a signal source; what its power can reach
  is a fact about its neighbours' block classes (spec-0100 §4.2); and no origin
  of a signal may reach a reader (spec-0146). Consumed by
  `delvewright_dsl::blockshape::redstone_conductor` / `redstone_source` /
  `redstone_reader` / `redstone_reads_above` / `redstone_origin`, which
  `compiler::signal` reads; an id the table does not hold
  answers `true` to each. **Cross-checked** against the
  Minecraft Wiki's *Conductivity* and *Mechanism* pages by
  `blockshape::tests::the_redstone_table_agrees_with_the_wiki` (the rows compared
  and the page wording are in the test).
  **Reproduce it**: `python3 tools/maintenance/dump-redstone.py [--check] [--work
  DIR]` (JDK ≥ 21 with `javap` on `PATH`, network for the mappings). Its pin,
  fetch and mapping steps are `dump-collision-tops.py`'s own, imported;
  `tools/maintenance/collision/RedstoneDump.java` names no obfuscated member; the
  dumper's state count must equal the rows' coverage; two runs give the same
  bytes.
- **`block-behaviour-1.21.11.tsv`** (in `crates/dsl/data/`) — what every 1.21.11
  block does, one row per block id (1,166 rows; same jar sha256 and mappings sha1
  as the collision table, both recorded in the file's header). Four columns, each
  a mechanical measure over the jar plus, where a measure cannot class a block, a
  declared reading list in the dumper whose entries name their read site; the
  dumper refuses to write while a block a measure found has no entry, or an entry
  names a class no found block has (spec-0146 §6, spec-0148 §6.1):
  `set_by`, the inputs of a player that may set a block of the id — `use`
  (`BlockBehaviour.useWithoutItem`, `useItemOn`), `touch`
  (`BlockBehaviour.entityInside`, `Block.stepOn`, `Block.fallOn`), `strike`
  (`BlockBehaviour.attack`), `shot` (`BlockBehaviour.onProjectileHit`), `burst`
  (`BlockBehaviour.onExplosionHit`, under a wind charge's burst) — each in
  the set when one of its hooks, as the block's class or an ancestor below
  `BlockBehaviour` declares it, reaches `LevelWriter.setBlock` / `removeBlock` /
  `destroyBlock` or `Level.setBlockAndUpdate` on a receiver assignable to
  `LevelWriter` through methods of the block's own class set (the one
  `dump-redstone.py` reads), every dispatch target and `invokedynamic` method
  handle followed (225 blocks: `use` 186, `touch` 49, `strike` 3, `shot` 42,
  `burst` 103);
  `sets`, per input of `set_by`, the property it sets, the values, how each holds
  (`stays`, `while`, `lapses=<ticks>`) and the bodies a `touch` counts — read for
  the lever, the buttons, the plates, the target and the hand-opened doors,
  trapdoors and gates (`SETS`), the per-block values those readings need (a button's
  `ticksToStayPressed`, a set type's `canOpenByHand`,
  `canButtonBeActivatedByArrows` and `pressurePlateSensitivity`) asked of the
  block's own object by `tools/maintenance/behaviour/BehaviourDump.java`; `self`,
  what the block does with no signal and no input — `flows` (a state carries a
  fluid, `!BlockState.getFluidState().isEmpty()`, qualified `[waterlogged=true]`
  where not every state does), `falls` (its class is assignable to `Fallable`),
  `breaks` (the support table gives a state a support or leaves it unjudged), the
  reading of each tick that runs (`TICKS`, per class that declares the
  `randomTick` of a state `isRandomlyTicking` answers, or the `tick` its
  `BlockBehaviour.onPlace` schedules through `ScheduledTickAccess.scheduleTick`),
  `unread` where a tick is not read, `rests` where no measure finds the block;
  `kept`, for each reader of the redstone table, whether a state given with no
  signal is kept (`KEPT`: `keeps[powered=false]` for the doors, trapdoors and
  gates; `reverts[power=0]` for dust and `reverts[powered=false]` for a repeater
  and a comparator, the state each returns to with no signal).
  **Why it exists**: an entry is a block whose own state a player's input sets
  (ADR-0041 §4.3, spec-0146 §6), and a write is bounded by what the block it lays
  does by itself (spec-0148 §6.2). Consumed by
  `delvewright_dsl::blockshape::block_set_by`, `block_sets`, `block_self` and
  `block_kept`, each the most adverse answer for an id the table does not hold.
  **Cross-checked** by five agreement tests in `blockshape::tests`, each against
  a list made by another method: the blocks `is_hand_pressed` names (each `use`,
  the bell none), `stepped_blocks` (each `touch`), `minecraft:target` (`shot`),
  the fluids `collision_class` knows (exactly the ids that flow in every state),
  and `doors_by_hand` (each opened by hand has `use` set `open` both ways,
  staying; the iron door and iron trapdoor have none).
  **Reproduce it**: `python3 tools/maintenance/dump-block-behaviour.py [--check]
  [--work DIR] [--drop ENTRY]` (JDK ≥ 21 with `javap` on `PATH`, network for the
  mappings). Its pin, fetch and mapping steps are `dump-collision-tops.py`'s, and
  its class set, bytecode read and mapped names `dump-redstone.py`'s, imported; it
  and its Java dumper name no obfuscated member; `--drop` removes one reading
  entry, under which the dumper refuses naming the blocks.
- **`press-faces-1.21.11.tsv`** (in `crates/dsl/data/`) — where on a block a
  player's use takes effect (spec-0150 §2.1), 68 rows over 3 block classes (same
  jar sha256 and mappings sha1 as the collision table, both in the file's header).
  The measure: every block whose use hooks (`BlockBehaviour.useWithoutItem`,
  `useItemOn`), through methods of the block's own class set, read the click's
  hit (`BlockHitResult.getDirection`, `HitResult.getLocation`) or hand it to a
  method outside that set — 59 blocks over 9 classes, the walk and the class set
  `dump-block-behaviour.py`'s. The reading, each entry with its read site in the
  dumper: `BellBlock` (`isProperHit`: no face of the Y axis, no hit above
  0.8124f of its height; floor along `facing`'s axis, wall across it, ceiling
  any side), `ChiseledBookShelfBlock` and `ShelfBlock` (`getHitSlot`: the
  `facing` face only); six classes whose hit chooses what a use does only under a
  held item are named and write no row. A block the table does not hold takes a
  use on every face; `blockshape::press_faces` reads it.
  **Reproduce it**: `python3 tools/maintenance/dump-press-faces.py [--check]
  [--work DIR] [--drop CLASS]` (JDK ≥ 21 with `javap` on `PATH`, network); it
  refuses while a found class has no entry, or an entry names a class no found
  block has, and `--drop` proves it.
- **`block-entities-1.21.11.tsv`** — the block entity type of every 1.21.11
  block that carries one (200 of 1,166 blocks over 29,671 states, 48 types;
  same jar sha256 and mappings sha1 as the collision table, both recorded in
  the file's header): the game's own `EntityBlock.newBlockEntity(BlockPos.ZERO,
  state).getType()` named by `BuiltInRegistries.BLOCK_ENTITY_TYPE.getKey`, over
  every state, a block whose states disagree refused. `moving_piston` makes
  none and has no row. **Why it exists**: the server makes a block entity for
  every such block it places, whether or not the write carries a compound,
  and saves it with the chunk; the world writer
  (`compiler::view::review::WorldMaker::block_entities`) reads
  `compiler::registry::block_entity_type` to write the same one (`DW1040`).
  **Cross-checked** against the pinned server's own data generator
  (`java -DbundlerMainClass=net.minecraft.data.Main -jar server.jar --reports`,
  `reports/registries.json`, `minecraft:block_entity_type`: 49 entries, the
  table's 48 plus `minecraft:piston`) by
  `registry::tests::the_block_entity_table_is_the_pinned_registry`.
  **Reproduce it**: `python3 tools/maintenance/dump-block-entities.py [--check]
  [--work DIR]` (JDK ≥ 21 on `PATH`, network for the mappings). Its pin, fetch
  and mapping steps are `dump-collision-tops.py`'s own, imported;
  `tools/maintenance/blockentity/BlockEntityDump.java` names no obfuscated
  member; the dumper's state count must equal the rows' coverage; two runs give
  the same bytes.
- **`support-1.21.11.tsv`** and **`support-bases-1.21.11.tsv`** (in
  `crates/dsl/data/`) — what every 1.21.11 blockstate needs beside it to
  survive, asked inside the pinned server jar (same jar sha256 and mappings
  sha1 as the collision table, both recorded in each file's header). Each state
  is set at `BlockPos.ZERO` in a proxy `LevelReader` holding nothing but it and
  air, with the vanilla block and fluid tags bound as a server reload binds
  them, and the game's own `BlockState.canSurvive(level, pos)` is asked once in
  air and then once for every neighbour cell and every registry state at it
  (1,232,322,553 calls). 29,671 states: 22,516 `free`, 6,618 `support`, 537
  `unjudged` (error 37 — a crop's or a mushroom's light; far 299 — a vine, glow
  lichen, sugar cane, chorus plant reading past its neighbours; none 201 — no
  single neighbour keeps it), collapsed to 1,621 rows. A support set is written
  as the nearest base the game names plus its exact differences; a seeded
  sample of 256 whole neighbourhoods per state (seed 1002) found no state held
  by a combination the single-neighbour reading misses, and 1,101
  neighbourhoods where a held state was still dropped by a second, killing
  condition. The bases table carries the CENTER/RIGID faces some rule asks
  (`isFaceSturdy` with `SupportType.CENTER`/`RIGID`) and the air, solid,
  still-water and falls-into (`FallingBlock.isFree`) flags, each column its own
  collapse: 4,602 rows.
  **Why it exists**: a block the build writes and the server drops — a wall
  torch on a glass pane, a lantern hung under air — was seen only by the
  staging-time written-world comparison (`DW0955`). Consumed by
  `delvewright_dsl::support`, which `DW1002` (its write arms read the falls-into
  flag too), the relight pass's fixture rule and `DW0354` judge by. Cross-checked against a sample of the Minecraft Wiki's
  placement statements (`crates/dsl/tests/it/support_wiki.rs`, 57 assertions; one
  disagreement, settled for the jar and written there).
  **Reproduce it**: `python3 tools/maintenance/dump-support.py [--check]
  [--work DIR]` (JDK ≥ 21 on `PATH`, network for the mappings). Its pin, fetch
  and collapse steps are `dump-collision-tops.py`'s own, imported;
  `tools/maintenance/support/SupportDump.java` names no obfuscated member, and
  the driver resolves each from the mappings by exact signature; the dumper's
  state count must equal each collapse's coverage, and two runs give the same
  bytes.

- **`block-renames-1.21.11.json`** (in `crates/dsl/data/`) — the block-id
  **renames** the pinned game's DataFixerUpper applies on load: an id 1.21.11
  does not have → the id it becomes, with the greatest `DataVersion` at which
  the old id still existed. **1 rename**, from **3** ids that ever left the
  block registry across the 43 releases up to the pin.
  **Why it exists**: the registry answers *does the pin have this id*, and every
  check that judges a NAME — the admission audit, a palette screen, a render
  surface — needs the different question *what will the pin HOLD*:
  `minecraft:chain` at DataVersion 2975 is `minecraft:iron_chain` once the
  fixer has run.
  **What is derived and what is not.** Which ids disappeared, and when, is fully
  derived from the `block` array of each release's own `registries/data.min.json`
  — so `valid_through` is a *lower bound* on the renaming schema, because the fix
  lands inside the development cycle between two releases and the fixer schedule
  is in the game jar, which nothing here reads. A file at or below the bound
  certainly pre-dates the fix; above it the table says nothing and the caller
  refuses. What each id BECAME is derived from Mojang's own recipe graph: the
  crafting recipe whose ingredient side is byte-identical across the version step
  and whose result moved from the removed id to an id the step added. For
  `chain` → `iron_chain` (nugget/ingot/nugget of iron, 1.21.8 → 1.21.9) that
  pairing is forced — which matters, since the same step added ten chain blocks
  and the registry's nearest-name suggestion for `chain` is `copper_chain`.
  **What it deliberately leaves out**: a removal the recipe graph cannot pair.
  Two exist (`grass_path` at 1.17, `grass` at 1.20.3), both uncraftable, and
  both are ABSENT rather than guessed — absence fails closed, so the audit still
  refuses the id and a reviewer sees a name the pin does not have. Inventing the
  pairing is the invented vanilla data the section below refuses.
  Consumed by `delvewright_dsl::blocks::BlockRegistry::loaded_id_at`, and through
  it by `delvec prefab audit`'s dead-id refusal (`DW0733`) and pre-pin warning
  (`DW0734`).
  **Reproduce it**: `python3 tools/maintenance/extract-block-renames.py
  crates/dsl/data/block-renames-1.21.11.json`. The script reads the same mcmeta
  mirror as the tables above, one `<version>-summary` branch per release; it
  refuses to run unless the newest release at or below DataVersion 4671 is the
  pin, and refuses any row whose `from` still exists at the pin, whose `to` does
  not, or whose bound is not below the pin.

- **`items-1.21.11.json`** — the `item` registry array from `registries/data.min.json`,
  each id namespaced (`minecraft:<id>`) to match DSL usage, de-duplicated and sorted.
  1505 items. Deterministic transform: `sorted(set("minecraft:"+i for i in item))`,
  pretty-printed with sorted keys.
- **`commands-1.21.11.json`** — the Brigadier command tree from `commands/data.min.json`,
  re-serialized deterministically (`json.dumps(sort_keys=True, indent=2)`) so it is
  diffable and byte-stable. Semantically identical to the source (key order only).
- **`command-writes-1.21.11.tsv`** — authored, not extracted (spec-0144 §5.2): the
  write class of every clause of `commands-1.21.11.json`, read by `compiler::writes`.
  Its unit tests hold it to that tree in both directions (every row a path the tree
  holds, every clause end reached by a row); every row is read against the pinned
  server jar by `tools/maintenance/read-command-writes.py`, whose record of each
  reading is in `docs/reference/authored-content.md`.
- **`condition-atoms-1.21.11.tsv`** — authored, not extracted (spec-0145 §4.1): the
  reading (`story`, `place`, `holding`, `entry`) of clause ends under `execute if` of
  `commands-1.21.11.json`, read by `compiler::condition`; a clause end no row names is
  opaque. Its unit tests hold it to that tree (every row a clause end the tree holds,
  the clause ends counted as read plus opaque); every row is read against the pinned
  server jar, recorded with its read site in `docs/reference/authored-content.md`.
- **`write-forms-1.21.11.tsv`** — authored, not extracted (spec-0148 §2.1): the forms
  a clause end of the four facts of `command-writes-1.21.11.tsv` may take, and the
  arguments that decide its target, read by `compiler::authored::forms`; a clause end
  of the four facts no row names has no form. Its unit tests hold it to
  `commands-1.21.11.json` (every row a clause end of the four facts, every target
  argument a node of its path, the clause ends counted as read plus unread); its
  record is in `docs/reference/authored-content.md`.
- **`entities-1.21.11.json`** — the `entity_type` registry array from
  `registries/data.min.json`, each id namespaced (`minecraft:<id>`), de-duplicated
  and sorted (same transform as the item registry). 157 entity types. Validates
  v0.3 wave mobs (`DW0173`).
- **`sounds-1.21.11.json`** — the `sound_event` registry array from
  `registries/data.min.json`, each id namespaced (`minecraft:<id>`), de-duplicated
  and sorted (same transform as the item/entity registries). 1838 sound events.
  Validates v0.6 `play-sound` / v0.4 `narrate.sound` ids (`DW0326`, spec-0014).
  **Reproduce it** (not a one-off — CLAUDE.md debug doctrine "automate the pitfall
  out of existence"): `python3 tools/maintenance/extract-sound-registry.py <registries/data.min.json>
  crates/delvec/data/sounds-1.21.11.json`. The script pins and checks the source
  SHA-256 and applies the transform `sorted(set("minecraft:"+i for i in sound_event))`,
  `json.dumps(indent=2, sort_keys=True)`.
- **`particles-1.21.11.json`** (in `crates/dsl/data/`) — every particle type the
  pinned game registers, each with `options`: whether the type takes options and
  so cannot be written as a bare id. 115 types, 18 of them options-taking.
  Validates the `particle` verb's id (`DW0941`, spec-0085). Taken from the pinned
  server jar itself, not a mirror: `tools/maintenance/extract-particle-registry.py`
  boots the game's registries, iterates the particle registry and asks each type
  twice — is it a `SimpleParticleType`, and is the type itself a `ParticleOptions`
  — refusing on any disagreement, then cross-checks the id set against the vanilla
  data generator's own `registries.json` report from the same jar. `--check`
  derives and compares against the committed file. Requires Java 21.

- **`item-stack-sizes-1.21.11.json`** — every item's `minecraft:max_stack_size`
  default component, from `item_components/data.min.json` in the same summary,
  namespaced to match DSL usage. 1505 entries — exactly the key set of
  `items-1.21.11.json` (a test pins that, so a future regeneration cannot let the
  two drift). Validates that a single-slot fill's `count` fits the stack
  (`DW0436`): `item replace block … container.<n> with <item> <count>` fails
  **silently** above the cap (rabbit stew caps at 1), the same silent-failure class
  `DW0431` exists for.
  **Reproduce it**: `python3 tools/maintenance/extract-item-stack-sizes.py
  <item_components/data.min.json> crates/delvec/data/item-stack-sizes-1.21.11.json`.
  The script pins and checks the source SHA-256, and refuses to default a missing
  component rather than silently assuming 64.

- **`item-combat-1.21.11.json`** — every item's `attack_damage` / `attack_speed` /
  `armor` / `armor_toughness` contribution, summed from the `add_value` modifiers of
  its `minecraft:attribute_modifiers` default component, plus its `minecraft:food`
  `nutrition`, from the same
  `item_components/data.min.json`. 127 entries (only items with a non-zero number).
  Feeds the spec-0023 time-to-kill arithmetic (`DW0472`) and the muster's armour
  floor. **Absence is
  a fact, not a gap**: an item missing here has no combat *attribute*, which is not
  the same as dealing no damage — a bow's damage is projectile code and appears in no
  vanilla data at all, which is exactly why `combat.rs` treats a projectile kit as
  "TTK not provable" instead of "TTK infinite".
  **Reproduce it**: `python3 tools/maintenance/extract-item-combat-stats.py
  <item_components/data.min.json> crates/delvec/data/item-combat-1.21.11.json`.
  The script refuses any non-`add_value` operation rather than mis-summing it.

- **`registries-1.21.11.json`** — the pinned registries no other vendored file
  holds (spec-0144 §3), from `registries/data.min.json` of the same summary
  (SHA-256 above), each id namespaced and each list sorted (a tag registry's
  ids without the `#`): `advancement` (1584), `attribute` (35),
  `data_component_type` (104), `enchantment_effect_component_type` (31),
  `enchantment_entity_effect_type` (15), `enchantment_location_based_effect_type`
  (16), `loot_condition_type` (19), `point_of_interest_type` (21), `recipe`
  (1470), `tag/block` (204), `tag/enchantment` (22), `tag/item` (198),
  `tag/point_of_interest_type` (3), `tag/worldgen/biome` (68),
  `tag/worldgen/structure` (20), `test_instance` (1), `trigger_type` (58),
  `worldgen/biome` (65), `worldgen/configured_feature` (224),
  `worldgen/structure` (34), `worldgen/template_pool` (188). Read through
  `compiler::registry::pinned`, the one entry point a check asks a pinned
  registry through, which answers `block`, `damage_type`, `enchantment`,
  `entity_type`, `item`, `mob_effect`, `particle_type`, `sound_event` and
  `tag/entity_type` from the files that already vend them, so no registry is
  vendored twice; `DW1148` reads it.
  **Reproduce it**: `python3 tools/maintenance/extract-pinned-registries.py
  <registries/data.min.json> crates/delvec/data/registries-1.21.11.json`. The
  script pins and checks the source SHA-256 and every count.

- **`item-components-1.21.11.tsv`** — the capability class of each item data
  component a stack may carry (spec-0144 §7): one `<component>\t<class>` row per
  classed component of `data_component_type`, a component with no row `any`.
  Authored, not extracted: each row's read site (the methods of the pinned
  server jar that read the component, by
  `tools/maintenance/read-component-readers.py`) is in
  `docs/reference/authored-content.md`. 23 rows, all `none`. `DW1149`'s
  component arm reads it; a test holds every row to the registry.

- **`damage-types-1.21.11.json`** — every damage type's `scaling` field plus its
  membership of the vanilla `#minecraft:bypasses_armor` tag, from
  `data/damage_type/data.min.json` + `data/tag/damage_type/data.min.json`. 50 entries.
  Feeds the spec-0023 incoming-damage arithmetic (`DW0473`). **The finding this table
  pins**: eight of the nine damage types the DSL exposes are
  `when_caused_by_living_non_player`, and `damage` emits a bare
  `/damage <target> <amount> <type>` with **no attacker** — so an Easy campaign's
  scripted hits are *not* halved by the `min(dmg/2+1, dmg)` formula. Only
  `minecraft:explosion` (`always`) scales. Deriving the arithmetic from the
  difficulty formula alone would have been wrong by 2× in the lenient direction.
  **Reproduce it**: `python3 tools/maintenance/extract-damage-types.py <damage_type/data.min.json>
  <tag/damage_type/data.min.json> crates/delvec/data/damage-types-1.21.11.json`.

- **`block-classification-1.21.11.json`** — every block's **form** (its shape
  class) and material **family**, derived from vanilla's own block tags and
  recipe graph in the same summary. 1166 blocks → **788 families**, 128
  multi-member covering 506 blocks, largest **20** (deepslate). Consumed by
  `tools/creator/block-appearance.py`'s screen and mix report (spec-0035), and by
  `gallery/prefab-generator/src/prefab_invariants/connections.rs`, whose `fence` / `pane` / `wall` connection classes
  are this table's `form` rather than a name-matched list of its own.
  **Why it exists**: palette selection needed to answer "what shape is this" and
  "what material is this derived from", and the only alternative was name
  morphology — which mis-merges in both directions (`packed_mud` is not
  `mud_bricks`; `end_stone` is not `stone`) and is exactly the invented data the
  section below refuses. Form is Mojang's own answer (`#slabs`, `#stairs`,
  `#walls`, `#fences`, `#doors`, `#trapdoors`, `#buttons`, `#pressure_plates`,
  `#all_signs`, resolved transitively because `#logs` is a tag of tags); `pane`
  is the one form vanilla has no tag for and is read off the blockstate
  connection signature `{east,north,south,waterlogged,west}`, which catches glass
  panes, iron bars and copper bars — 26 blocks — and nothing else. Family is the
  connected components of "one block stock becomes another block": stonecutting,
  cooking, and crafting recipes with **exactly one ingredient, and it a block**.
  That last clause is load-bearing rather than fussy: `granite` is
  `diorite` + `quartz` and `andesite` is `diorite` + `cobblestone`, so counting
  "one block-valued ingredient among any others" welds the whole stone group into
  a 41-member component and makes diorite's family read 41 instead of 7.
  **What it deliberately does not do**: spec-0035 §3.4 recommends unioning the
  graph with `#planks`, `#logs`, `#wool`, `#terracotta`, `#stone_bricks`,
  `#sand`, `#dirt`, `#leaves` and `#copper`. Measured, that takes the largest
  family from 20 to **87** — a species' planks already reach its stairs, slabs,
  doors and buttons through the recipe graph, so welding the twelve species
  together welds everything downstream of them, and it breaks spec-0035's own
  45-member runaway guard. The purely-derived table is what ships;
  `--family-tags` and `--loose` reproduce both measurements.
  **Reproduce it**: `python3 tools/maintenance/extract-block-classification.py
  <tag/block/data.min.json> <recipe/data.min.json>
  crates/delvec/data/block-classification-1.21.11.json`. The script pins and
  checks both source SHA-256s and the block count, and picks each family's
  representative as its lexicographically smallest member so the output cannot
  depend on edge order (ADR-0006).

- **`entity-tags-1.21.11.json`** (in `crates/dsl/data/`) — vanilla's built-in
  `entity_type` tags, from
  `data/tag/entity_type/data.min.json` in the same summary: tag id (namespaced,
  so a lookup reads like the `#minecraft:<tag>` a datapack would write) → its
  sorted values. 46 tags. These are **Mojang's own answers to "which entity types
  do X"**, which is the only acceptable source for such a question here — the
  alternative is a hand-written species table, i.e. exactly the invented vanilla
  data this file's next section refuses.
  Feeds `DW0382` (which bodies may march a lane) via `#minecraft:raiders`, and
  that tag is the reason the table lives in the DSL crate: `DW0382` is decidable
  from the declaration alone and is therefore a validation-tier rule, and before
  it read the tag it answered from a five-species array the pinned game
  disagreed with. Choosing `#minecraft:raiders` for that question is itself a
  claim about the game, and `tools/maintenance/check-patrol-types.py` is what falsifies it:
  it re-derives the set three ways from the pinned server jar — the tag, the
  entity types whose class is a `PatrollingMonster`, and the entity types whose
  class is a `Raider` — and requires all three to name the same species. It also
  checks that of every class in the jar carrying `Patrolling` / `PatrolLeader` /
  `patrol_target` as string constants, exactly one stands in some entity's
  superclass chain, which is what makes the class test the whole answer rather
  than a plausible one.
  Feeds `DW0496` (daylight-burning staging) via `#minecraft:burn_in_daylight`,
  the tag the 1.21 engine itself tests before running a mob's sun-burn tick. The
  tag is about which types run that tick, **not** about which types the fire then
  hurts: `minecraft:wither_skeleton` is in it and is fire-immune, and fire
  immunity is a hardcoded entity-type property that appears in no vanilla data
  branch — so `daylight.rs` carries that one exclusion explicitly, cited, rather
  than pretending the tag alone is the whole rule.
  **Reproduce it**: `python3 tools/maintenance/extract-entity-tags.py
  <data/tag/entity_type/data.min.json> crates/dsl/data/entity-tags-1.21.11.json`.

- **`peaceful-despawn-1.21.11.json`** (in `crates/dsl/data/`) — the entity types
  the game **discards while the world is peaceful**, namespaced and sorted. 38 of
  the 157 types. Read straight out of the pinned server jar (`versions.toml`
  `[minecraft]` `server_jar_sha256`
  `f83b8e093865806f931c7e34aae41b177d4c076335263dd124c75d6d65dd1726`) with the
  official server mappings from piston-meta. Every ticked entity runs
  `Entity#checkDespawn()`, which five classes declare: `Entity` and
  `EnderDragon` (empty — never discarded), `Mob` and `WitherBoss` (discarded on
  peaceful unless the type's `EntityType#isAllowedInPeaceful()` holds;
  `EntityType.Builder#notInPeaceful()` clears it), and `ShulkerBullet`
  (discarded on peaceful unconditionally). The extractor asserts those five are
  the whole list, checks each body's bytecode reads exactly the facts its
  classification claims, and cross-checks the 37 types whose flag is false at
  runtime against the 37 registrations whose builder chain calls
  `notInPeaceful()` in `EntityType`'s static initialiser — two methods that
  share nothing but the jar. It lives in the DSL crate because the derived
  difficulty (`delvewright_dsl::derived_difficulty`) is read by validation
  (`DW0469`) and by the emitter alike. **Reproduce it**:
  `JAVA_HOME=<a JDK 21> python3 tools/maintenance/extract-peaceful-despawn.py`
  (`--check` to compare without writing).

- **`entity-seats-1.21.11.json`** (in `crates/dsl/data/`) — the entity types whose body **sits when its save data says so**, each with the key that says it (`Sitting`). 4 of the 157 types: `cat`, `fox`, `parrot`, `wolf`. Read out of the pinned jars: the server jar (`versions.toml` `[minecraft]` `server_jar_sha256` `f83b8e093865806f931c7e34aae41b177d4c076335263dd124c75d6d65dd1726`) with the official server mappings, and the 1.21.11 client jar (sha1 `ba2df812c2d12e0219c489c4cd9a5e1f0760f5bd`, from piston-meta) with the client mappings. A type is a row when both readings hold: (1) a class on its body's chain names the key in `addAdditionalSaveData` and in `readAdditionalSaveData`, which must name the same classes (`TamableAnimal`, `Fox`); (2) a renderer or model class of the client asks that class's seat getter (`isInSittingPose`, `isSitting`) of a receiver on the type's chain. Two types save the key and are never drawn seated, `nautilus` and `zombie_nautilus`, and are no rows. Lives in the DSL crate because the refusal (`DW1101`) is a validation rule. Measured on the pinned server in `docs/reference/npc-moves.md` §2. **Reproduce it**: `JAVA_HOME=<a JDK 21> python3 tools/maintenance/extract-entity-seats.py` (`--check` to compare without writing).

- **`entity-steering-1.21.11.json`** (in `crates/dsl/data/`) — the entity types
  that **carry a player rider**, each with its vehicle kind (`boat`, `minecart`,
  `mount`), the medium it moves in, the riders it seats, whether it is summoned
  `Tame`, and the item a rider holds to steer it. 22 of the 157 types: 10 boats,
  the minecart, 11 mounts, 2 steering items. Read out of the pinned server jar
  (`versions.toml` `[minecraft]` `server_jar_sha256`
  `f83b8e093865806f931c7e34aae41b177d4c076335263dd124c75d6d65dd1726`) with the
  official server mappings: a boat's class extends `AbstractBoat` and not
  `AbstractChestBoat` (cross-checked against the tag `#minecraft:boat`); the
  minecart is the class `Minecart`; a mount is in `#minecraft:can_equip_saddle`
  and overrides `LivingEntity#tickRidden` (cross-checked: it draws a `saddle`
  slot in `entity-slots-1.21.11.json`); seats from the bytecode of the first
  `Entity#canAddPassenger` on the class chain; a steering item is a
  `FoodOnAStickItem` by its `canInteractWith` field (cross-checked: its type
  implements `ItemSteerable`). It lives in the DSL crate because the vehicle's
  kind is derived where the document is validated (`DW1096`). **Reproduce it**:
  `JAVA_HOME=<a JDK 21> python3 tools/maintenance/extract-entity-steering.py`
  (`--check` to compare without writing).

- **`entity-variants-1.21.11.json`** (in `crates/dsl/data/`) — the **variant
  properties** each entity type carries, the values each takes and the NBT a
  `/summon` writes it under: 23 of the 157 types, 31 properties, 23 value
  domains. Read out of the pinned server jar (`versions.toml` `[minecraft]`
  `server_jar_sha256`
  `f83b8e093865806f931c7e34aae41b177d4c076335263dd124c75d6d65dd1726`) with the
  official server mappings: the 25 `<entity>/<property>` data components (the
  types reading each one through `applyImplicitComponent` cross-checked against
  the types of the class that saves it) and three saved appearance fields
  (horse markings, villager profession, panda gene); each NBT key a string
  constant of its class's `addAdditionalSaveData`; values from the jar's
  registry data files, the built-in villager registries and each enum's id by
  reflection. Measured on the pinned server by
  `tools/maintenance/probe-entity-variants.py` (331 reads, 0 disagreeing). It
  lives in the DSL crate because a body's variant is validated where the
  document is (`DW1131`, `DW1132`) and written by one rule the emitters share.
  **Reproduce it**: `JAVA_HOME=<a JDK 21> python3
  tools/maintenance/extract-entity-variants.py` (`--check` to compare without
  writing).

- **`timeline-day-1.21.11.json`** and **`timeline-moon-1.21.11.json`** (in
  `crates/dsl/data/`) — **not** from the misode summary: read straight out of the
  pinned server jar, `versions.toml` `[minecraft]` `server_jar_sha256`
  `f83b8e093865806f931c7e34aae41b177d4c076335263dd124c75d6d65dd1726`, whose
  bundled `META-INF/versions/1.21.11/server-1.21.11.jar` (sha256
  `ec47239a8de246335e1d54f6ac319bd35641778eb4b6a6da06372840d02fcebc`) holds them
  at `data/minecraft/timeline/day.json` (sha256
  `6b6a64255d75579e0d3777d37174860c52899e01d77ea80a2daac87dd41719bf`) and
  `data/minecraft/timeline/moon.json` (sha256
  `947352a0fec398da6d227ab8becd32d5cbf35aa8ec47b0071de2d1273b35ccd3`). Copied byte
  for byte with **one trailing newline appended** — the jar's files end at `}`,
  and that newline is the only edit `delvec fmt --check` asks of a tracked JSON
  file. Feeds `delvewright_dsl::celestial` (spec-0081): the moon's eight phase
  names and their order, the `visual/sun_angle` keyframes and cubic-bezier ease
  the scenes' sun and the celestial position table read, the
  `gameplay/sky_light_level` ramp the light model judges, and the
  `gameplay/monsters_burn` window `DW0496` reads.
  **Check or reproduce it**: `python3 tools/maintenance/extract-timelines.py
  <server.jar> [--write]` — refuses a jar off the pin, and without `--write`
  refuses any difference between the jar's bytes and the committed ones.

- **`item-equippable-1.21.11.json`** — every item that carries the
  `minecraft:equippable` default component (84), from `item_components/data.min.json`
  above, with its declared `slot`, its `asset_id`, its `allowed_entities` (always a
  list) and its derived **kind** — `armour` (an asset and a `head`/`chest`/`legs`/`feet`
  slot), `wings` (an asset with a `wings` layer), `animal` (an asset with a `*_body`
  or `*_saddle` layer) or `item` (no asset) — plus `asset_layers`, every equipment
  asset's layer types. Counts: slots `body` 44, `head` 16, `chest` 8, `feet` 7,
  `legs` 7, `saddle` 1, `offhand` 1; 45 with an allowed list; kinds 29 / 1 / 45 / 9;
  44 assets, 18 layer types, 15 of them a body or saddle layer. Feeds `DW0898`
  (a piece where the body shows it, spec-0067) through `ItemRegistry::equippable`.
  The asset half is a second source: **the pinned client's equipment assets**,
  `misode/mcmeta` tag `1.21.11-assets` @ commit
  `c5b876288e0df01b5cd5798434b066ab97eff88c`, the 44 files under
  `assets/minecraft/equipment/`, whose sorted `sha256sum` listing (`<hex>  <name>`
  per line) hashes to `150b585538e2295db9daee16e3fce4c23ac5bcdddc85358208b8e7adadbf78bb`.
  **Reproduce it**: `python3 tools/maintenance/extract-item-equippable.py
  <item_components/data.min.json> <assets/minecraft/equipment dir>
  crates/delvec/data/item-equippable-1.21.11.json`. The script pins both digests and
  every count above, refuses a mismatch by exit status 1, and writes the same bytes
  on every run.

- **`entity-slots-1.21.11.json`** (in `crates/dsl/data/`) — **the body table**: one
  row per living entity type of the pinned registry (92 of the 157), each naming the
  client renderer class registered for it, and per slot the piece kinds its
  equipment layers draw, the body/saddle layer type, and the state a conditional
  hand is drawn in. **Authored, not extracted**: no data file the game ships says
  which entity types carry `HumanoidArmorLayer`, `CustomHeadLayer`, `WingsLayer` or a
  hand layer — that is client code. It is read from the pinned 1.21.11 client's
  `net.minecraft.client.renderer.entity` package under Mojang's published mappings
  (`EntityRenderers` for the registration, each renderer's class chain for its
  `addLayer` calls; `SharedConstants.WORLD_VERSION` 4671). The copy read is the GitHub
  mirror `rrrRex1024/minecraft-1-21-11-source` @ `fb136698`, an unlicensed
  redistribution read for facts and adopted from in nothing (ADR-0013); the
  reproducible instrument is the pinned client jar under the official mappings. A
  second reading by script over the same classes' `addLayer` calls agrees on every
  per-slot count; the one row it cannot reach by class chain is the ender dragon,
  whose renderer is not a `LivingEntityRenderer` and whose row draws nothing. Held
  every day by `crates/delvec/tests/it/equipment_tables.rs` to the entity-type tags
  (the saddle rows equal `#minecraft:can_equip_saddle`), to the item table (the body
  rows are the body items' allowed lists plus `minecraft:skeleton_horse`) and to the
  equipment assets (the 15 body/saddle layer types). Nothing in the tree renders an
  entity, so visibility itself is confirmed once by eye on the demo level. Re-read
  from the client when ADR-0009 moves the pin. Feeds `DW0898` and `DW0496`'s
  prescription.

- **`environment-attributes-1.21.11.json`** — every environment attribute the
  pinned game registers (45: 20 `admitted`, 5 `overridden`, 20 `gameplay`), each
  with the `AttributeTypes` field it is built from, the value shape a campaign
  writes (admitted ids only), the range its codec rejects outside of (or `null`),
  and the modifier the overworld's timelines key it with; plus `records`, the
  fields of the six record codecs a structured value is built from, each required
  or optional with its codec's range. Read for spec-0080 by
  `tools/maintenance/extract-environment-attributes.py` from the pinned server jar
  (sha256 `f83b8e093865806f931c7e34aae41b177d4c076335263dd124c75d6d65dd1726`, its
  bundled `META-INF/versions/1.21.11/server-1.21.11.jar`), the 1.21.11 client jar
  (sha256 `1473c9489ac50fda3c435049a76a70d61a10b8610db27f5ba9d8756b686cd3bd`) and
  Mojang's official 1.21.11 server mappings (piston-meta `server_mappings`, sha1
  `5621e9253f05fd57872bbe7f8ddf5f9a7d525955`). Method: (1) every `.class` of each
  jar scanned for `(visual|audio|gameplay)/[a-z_]+`, minus the strings that name a
  loot table in the same jar (`gameplay/fishing`, `gameplay/hero_of_the_village`
  and seven more) — the two jars' lists must be identical or the script refuses;
  (2) the ids `EnvironmentAttributes.<clinit>` registers must equal that list, and
  the registries summary's `environment_attribute` registry (mcmeta, sha256
  `7efb1849…cf28f9` above) holds the same 45; (3) type and range per id from the
  same `<clinit>` (`valueRange(AttributeRange.UNIT_FLOAT | NON_NEGATIVE_FLOAT)`,
  bounds from `AttributeRange.<clinit>`), validated at load by
  `EnvironmentAttribute.valueCodec`; (4) scope: `gameplay/` is out of scope
  (spec-0080 §2.4), a `visual/` id an overworld timeline keys with `override`
  (`dimension_type/overworld.json`, `#minecraft:in_overworld` expanded) is
  `overridden`, the rest `admitted`. Feeds `DW0928`.
- **The particle arm of `DW0928`** reads the one particle table,
  `crates/dsl/data/particles-1.21.11.json` (above, written by
  `tools/maintenance/extract-particle-registry.py`). The same script reads
  `ParticleTypes.<clinit>` in the pinned server jar through the same mappings as
  a second method — a type registered by `register(String, boolean)` returns a
  `SimpleParticleType`; at 1.21.11, 115 types, 97 simple, 18 taking options —
  and refuses when that reading disagrees with the table in any id or answer.
- **`entity-bodies-1.21.11.json`** — every registered entity type (157) with its
  bounding box (`width`, `height`, from `EntityType#getWidth()`/`#getHeight()`) and
  the distance the server tracks it at (`tracking_range`, chunks, from
  `EntityType#clientTrackingRange()`). Read for spec-0110 (the framing proofs) and
  read again as the one body-size source of `nav::entity_dims` (a happy ghast is
  4.0 x 4.0, so an NPC or actor wearing it gets a box and clearance proof of that size), by
  `tools/maintenance/extract-entity-bodies.py` from the pinned server jar's bundled
  `META-INF/versions/1.21.11/server-1.21.11.jar` through Mojang's official 1.21.11
  server mappings (piston-meta `server_mappings`, sha1
  `5621e9253f05fd57872bbe7f8ddf5f9a7d525955`). Two methods: (1) a dumper boots the
  registries and asks every type; (2) `EntityType.<clinit>` is disassembled and each
  registration's `sized(FF)` and `clientTrackingRange(I)` arguments are read. At
  1.21.11 all 157 chains state a box and 156 a tracking range (the one that states
  none, `minecraft:dolphin`, takes the builder's default — every unstated value must
  be one value or the script refuses), and every stated value equals the runtime
  answer. Feeds `DW1034` (a body subject sent and drawn) and the assembly
  `view_range` derivation.
- **`entity-engagement-1.21.11.json`** — every registered entity type (157) with
  its mob category (`EntityType#getCategory()`, by its serialised name) and, for
  the 89 whose `DefaultAttributes` supplier carries it, the base value of
  `minecraft:follow_range` (`AttributeSupplier#getBaseValue`, what `attribute …
  base reset` restores), by `tools/maintenance/extract-entity-engagement.py` from
  the pinned server jar through the same mappings as `entity-bodies-1.21.11.json`.
  Two methods: (1) a dumper boots the registries and asks every type; (2)
  `DefaultAttributes.<clinit>` is disassembled and each supplier's builder chain
  is followed (up the class chain, as `invokestatic` resolves) until a
  `FOLLOW_RANGE` add states the value. At 1.21.11 all 89 chains state one and
  every one equals the runtime answer; the two methods see the same 89 types.
  Pillager 32, vindicator 12, zombie 35, skeleton 16, warden 24. Read by
  `nav::follow` (the reach of a fight, spec-0016 §6) and the engagement PackTest.

- **`body-classes-1.21.11.tsv`** — what a body of every registered entity type
  (157) does, one row per type: `solid`, `moves`, `harms`, `changes_blocks`,
  `runs_commands` and the columns left unread (spec-0148 §8.1), by
  `tools/maintenance/dump-body-classes.py` from the pinned server jar through the
  same mappings as `entity-bodies-1.21.11.json` (sha256 and sha1 in the file's
  header). Each column is a mechanical measure — a class of the type overriding
  `Entity.canBeCollidedWith`; assignable to `Mob`, `Projectile`, `Enemy`; a
  default supplier carrying `attack_damage`; a block write
  (`LevelWriter.setBlock` / `removeBlock` / `destroyBlock`,
  `Level.setBlockAndUpdate`, `Level.explode`, or a block class's method that
  makes one) or a `BaseCommandBlock` / `BaseSpawner` call from the type's own
  classes — and a declared reading list for the types a measure flags, each entry
  with its read site; an unread column stands at its most adverse value. A type's
  class is its registration's factory in `EntityType.<clinit>` (`javap -c -p -v`,
  the `invokedynamic` method handles followed), and `ServerPlayer` for the player,
  which no factory makes. Two methods name the types: that read, and a dumper
  (`tools/maintenance/bodyclasses/BodyClassDump.java`) that boots the registries
  and asks every type for its category and attack damage; they name one set.
  Read by `compiler::bodyclass`. **Cross-checked** by `bodyclass::tests` against
  `peaceful-despawn-1.21.11.json` and the `monster` category of
  `entity-engagement-1.21.11.json`, and by the integration test
  `body_classes_engine`, which holds every type the gallery primary summons to a
  row with no column unread.
  **Reproduce it**: `python3 tools/maintenance/dump-body-classes.py [--check]
  [--work DIR] [--drop COLUMN:TYPE]` (JDK ≥ 21 with `javap` on `PATH`, network for
  the mappings).

- **`item-use-duration-1.21.11.json`** (in `crates/dsl/data/`) — every item the pinned game holds in use (74 of 1505) with its use duration in ticks, from `Item#getUseDuration(ItemStack, LivingEntity)` on the item's default stack, by `tools/maintenance/extract-item-use-duration.py` from the pinned server jar through the official 1.21.11 server mappings (same verification as `entity-bodies-1.21.11.json`). Two methods: (1) a dumper boots the registries and asks every item; (2) the same jar's data generator report (`reports/items.json`) — all 43 items carrying `minecraft:consumable` take `consume_seconds × 20` ticks at runtime. The goat horn reads its duration through its holder's registries, so it is resolved from its default instrument (`ponder_goat_horn`) and the jar's `data/minecraft/instrument/ponder_goat_horn.json` (`use_duration` 7.0 s, 140 ticks). Lives in the DSL crate because `DW1092` (spec-0134 §3) is a validation rule. sha256 `6580c367de73be2fb7c6a0f83ffb80e7f9bc2f973301dced8f714d16ee33288e`.

- **`item-use-places-block-1.21.11.json`** (in `crates/dsl/data/`) — every item whose use in the air places a block (2 of 1505: `minecraft:frogspawn`, `minecraft:lily_pad`), the items of `PlaceOnWaterBlockItem`, by `tools/maintenance/extract-item-use-places-block.py` from the pinned server jar through the official 1.21.11 server mappings (same verification as `item-use-duration-1.21.11.json`). Two methods that must agree: (1) a dumper (`placeuse/PlaceUseDump.java`) boots the registries and asks every item whether it is an instance of the class; (2) `javap -v` over `Items`: the items registered through a method handle that constructs the class, named by the field that holds the registration. Lives in the DSL crate because `DW1160` (spec-0147 §11) is a validation rule.
- **`serverbound-play-packets-1.21.11.json`** (in `crates/dsl/data/`) — the 66 packets a 1.21.11 client sends in the play state, by `tools/maintenance/extract-serverbound-play-packets.py` from `minecraft-data` 3.112.0 as `harness/package-lock.json` pins it (`pc/1.21.11/protocol.json`, `play.toServer`). Two methods that must agree: the varint id mapper and the codec's params switch. `crates/dsl/tests/it/play_inputs.rs` holds the table in `docs/reference/authored-content.md` to it in both directions. License of `minecraft-data`: MIT.

### The item-holder table, read from the jar and written in source

`delvewright_dsl::holders` (spec-0111) holds the item-holder class's entity
families — `minecraft:item_frame`, `minecraft:glow_item_frame`,
`minecraft:armor_stand` — with each kind's scene keys, hitbox, slot
vocabulary, the stand's click bands and filter bits, and the owned-key rules.
It is not a vendored file: it was read from the pinned 1.21.11 dedicated
server jar — the bundled `META-INF/versions/1.21.11/server-1.21.11.jar`,
sha256 `ec47239a8de246335e1d54f6ac319bd35641778eb4b6a6da06372840d02fcebc`,
from the dedicated-server download `versions.toml` pins — disassembled with
`javap -c -p` and named through Mojang's official 1.21.11 server mappings
(`server.txt`, sha1 `5621e9253f05fd57872bbe7f8ddf5f9a7d525955`): the save keys
from `ItemFrame.readAdditionalSaveData`, `BlockAttachedEntity.readAdditionalSaveData`
and `ArmorStand.readAdditionalSaveData`; the slot names from `SlotRanges`; the
filter bits from `EquipmentSlot.<clinit>`; the bands from
`ArmorStand.getClickedSlot`; the hitboxes from `EntityType.<clinit>`. Every
entity id is held to the vendored `entities-1.21.11.json` by a test
(`crates/delvec/tests/it/holder_table.rs`) that shares no configuration with that
reading.

### What vanilla data does NOT provide (and what the compiler does about it)

Mojang publishes no per-entity default attributes — mob base `max_health` and
`attack_damage` live in code, and no branch of the mcmeta summary carries them.
The winnability arithmetic therefore runs its numeric time-to-kill bound **only**
where the campaign declares `attributes.max_health` on the stack, and says so out
loud (`DW0475`) rather than inventing a health table. Inventing one is the
"invented precision" this codebase already refuses for `MODEL_MARGIN`
(`clearance.rs`). A species' `follow_range` is not invented either: it is read
from the jar's code (`entity-engagement-1.21.11.json`, below).

## Default-font glyph metrics (measured, not vendored)

`crates/delvec/src/compiler/textfit.rs` carries the vanilla default font's glyph **advance
widths** (`DW0330`'s width model). These are *measured from the client jar*, which is
EULA-bound and must never be committed — so the numbers live as a Rust constant and
the measurement is reproducible instead of vendored.

**Reproduce it** (debug doctrine — "automate the pitfall out of existence"):

```sh
python3 tools/maintenance/extract-font-metrics.py <minecraft-1.21.11-client.jar>
```

Stdlib-only (its own PNG decoder — the sheets are 1-bit indexed + `tRNS`). Prints a
JSON report; `ascii.advances` is the 95-entry table (index = codepoint − 0x20) that
must equal `ASCII_ADVANCE`, and `bottom_line` carries the full-width advance.

What it establishes, all verified against 1.21.11 client bytecode rather than assumed:

- **Provider order is first-wins.** `minecraft:default` stacks
  `space → nonlatin_european → accented → ascii → unihex`. (`FontManager` prepends
  each provider then reverses the list; the two inversions cancel.) Only `ascii.png`
  serves printable ASCII.
- **Bitmap advance** = `round(inkColumns * height / cellHeight) + 1`. The ASCII sheet
  is 8×8 at height 8, so advance = ink + 1. 68 of 95 printable ASCII are 6 px.
- **Unihex advance** = `(right - left + 1) / 2 + 1`, but `size_overrides` in the font
  definition pin the CJK blocks to columns 0–15 and win outright over measured ink —
  so every Han glyph and every full-width punctuation mark is **9**, against a Latin
  letter's 6. Ratio **9:6 = 1.5**, not the 2× a "CJK counts double" rule assumes.
- **The trap**: `— – … " " ' ' ·` sit next to the CJK blocks and are common in Chinese
  copy, but `nonlatin_european.png` is declared *before* `unihex`, so they resolve to
  bitmap glyphs (9, 7, 8, 5, 5, 3, 3, 2) — **not** full-width. `PUNCT_ADVANCE` pins them.
- The unihex definition and `unifont.zip` are **not in the jar** (the jar's copy is an
  empty stub); they come from the downloaded asset store, which the script locates via
  the launcher's version manifest / asset index.
- Caveat: with the client's **Force Unicode Font** option the stack becomes
  `[space, unihex]` and Latin collapses to ~4, making the ratio 9:4. The model budgets
  against the vanilla default.

| Vendored file | SHA-256 |
|---|---|
| `items-1.21.11.json`    | `3965d9d5aabc0a2e6270b9e15c4faed76b67b93663d3136fa6ca6ca6f9371e8c` |
| `commands-1.21.11.json` | `8e48958913bbd604bc6a084fa04f139c6012fbe6706391c79b265158221ff6ac` |
| `entities-1.21.11.json` | `a10cc5f3dc042dfb632e87131823846011586d19bd97814bf62b1fa6e66160d2` |
| `sounds-1.21.11.json`   | `841adcd38b83410bed32d57bab909829ce796c1ecd959f2891fcafbf427bc16c` |
| `item-stack-sizes-1.21.11.json` | `a896955918220c489ab2225db6772cd417a0273d94d8dd691029572566e1b5ee` |
| `item-combat-1.21.11.json` | `362288eae4c77d9c53d91547b5735c00d739cafc95e1ab2ef57cd1343b9d29ff` |
| `damage-types-1.21.11.json` | `c3daed77f2557dc7fd784d373e74c1d67b45157bb812c8e4dee761db4696b6fd` |
| `blocks-1.21.11.json` | `e38653d774e3e837dbb74f8baa05d2687741e56eb7e702c03218c31bd2481087` |
| `block-defaults-1.21.11.json` | `98ba9886b8bdf648e8ff74ffe8c817932e987037111427343613eefa1c37da3d` |
| `block-renames-1.21.11.json` | `255937f801a71bb38fe92e7a5c16da74de934b88311b7ba68b62a0929e6756b5` |
| `block-classification-1.21.11.json` | `58f80ca8bee1ed84e4cc64c3f4fda9d26cfba5f993c015489f3352c824a0e13d` |
| `collision-tops-1.21.11.tsv` | `f4ea1e01f4463272ef527bafcbb36dbe4d8669e58fabfda5ec54c307469196bc` |
| `outline-shapes-1.21.11.tsv` | `c5093ddf1b175a8eb35c300d6163240349a665b5291cf93a14d21b1324685501` |
| `faces-1.21.11.tsv` | `ba718f855a73609ebd15f9ede83b43fec9f2bc1db2f53de0ba10ad8289ce8ad4` |
| `occlusion-1.21.11.tsv` | `a867d92c5144be884c17c4627735e691fb395b6ab5f0c302cd99e188447c3cc7` |
| `light-block-1.21.11.tsv` | `78125571c524732059d502b5144307d34dcb62a15c897f3e943f2793a19f4de9` |
| `redstone-1.21.11.tsv` | `89d9aec6b59532b8bdd52ee80fc701b359aee938e4779422528e16c54427df12` |
| `block-behaviour-1.21.11.tsv` | `6075f3f27793155c1ec6fa305992038a4356dffb1031a39733fe6d3a1f7b7a4d` |
| `press-faces-1.21.11.tsv` | `2e61e2b426b77a0292bd96cab6c2cd5ce173ede94008ff256161d397360cab97` |
| `dispenser-acts-1.21.11.tsv` | `b07dde05f2682edbba2c8b650d7033df6b753c91ef786a87673a635fe7f73d77` |
| `block-entities-1.21.11.tsv` | `0c302bdc0e3830886accc0c7f1305e65cceae0faf7b936050e1db635ddab2ca0` |
| `support-1.21.11.tsv` | `c70c0fab67a9c236b7df85f7107a667f4c56f9142f3c1300f7ead807ca45cd4b` |
| `support-bases-1.21.11.tsv` | `c6769b88424488fe1b82888989f4d291890efe786381571eec406afc576a53d4` |
| `particles-1.21.11.json` | `a64121b11f5fe66ea4a03a16d655cd09dfe590e5434ea142688078b780b027c7` |
| `entity-bodies-1.21.11.json` | `77fd204e55ec3212359dd2bbca5124c403c76c25953924a38d07dcfdb27b14a9` |
| `entity-engagement-1.21.11.json` | `a15902706bba27d8a8e09825a489fc8d23e6778521287c3f80d288705dc9670c` |
| `body-classes-1.21.11.tsv` | `6428b66fcd13f2d001e0f86e4e571954a20227ca83df82800c7f29e38e8d98c5` |
| `registries-1.21.11.json` | `736cad122e348b580b734c42c43f3a41bd43406885af42947748aa3aa5b9d150` |

## Not committed

The Mojang server jar is **never** committed (Mojang EULA, ADR-0010). It was not
downloaded on this host (Java 21 unavailable). If a future refresh runs the
official generator, add the jar path to `.gitignore` before generating.

## Derived list vendored elsewhere

- **Enchantment ids (43, 1.21.11)** — the `enchantment` registry array from the
  same `registries/data.min.json` above, namespaced and sorted by the same
  transform. Because it is small and stable it is **inlined** as
  `delvewright_dsl::registry::ENCHANTMENT_IDS_1_21_11` rather than committed as
  a data file here, matching the precedent set by `EFFECT_IDS_1_21_11`. Used by
  `DW0433` to validate actor/wave `equipment` and stage-5 `loot` enchantments
  (spec-0021).
