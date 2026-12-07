# delvec

The delve creator for **Minecraft Java Edition 1.21.11** adventure maps: one
binary holding everything you do to a map, from the first document to the
pictures you judge it by.

You describe a map as JSON — the world and its areas, the NPCs, the classes
players pick from, the quest plan, the quests, the dialogue. `delvec` type-checks
those documents, proves every objective is reachable and every quest completable,
assembles the world from a library of structure prefabs, and writes a datapack
plus the world and server assets that make it playable. It also renders what you
have built, so you look at a map before you believe it. Every command the
story needs is emitted for you; what no document holds — a side game's score,
an enchantment of the map's own — is written as the game's own files beside the
documents, and `delvec` refuses such a file where it is broken, acts on the
server, or writes something a proof rests on.

The same documents and the same seed always produce byte-identical output.

## Install

```sh
cargo install delvec
```

Prebuilt archives — Linux (x86-64 and arm64, glibc), macOS (Apple Silicon and
Intel), Windows (x86-64), each with a published SHA-256 — are on the
[releases page](https://github.com/stellarfeline/delvewright/releases/latest).
Every archive carries the whole binary, GPU rendering included.

## Use

```sh
delvec --version                        # engine, campaign-format and Minecraft versions
delvec schema --stage all               # the JSON Schema every stage is written against
delvec validate <campaign-dir>          # schema + cross-document reference checks
delvec analyze  <campaign-dir>          # + quest-graph reachability and deadlock proofs
delvec build    <campaign-dir> -o out   # datapack, world, and server assets
delvec viewer   <prefab.nbt>   -o page.html   # look at a room before you ship it
```

`build` implies `analyze`, which implies `validate`. `<campaign-dir>` holds one
JSON file per stage (`world.json`, `npcs.json`, `classes.json`,
`quest-plan.json`, `quests.json`, `dialogue.json`), optionally a `world-edits.json`
edit script, the map-pipeline documents (`geometry-brief.json`,
`layout-graph.json`, `site-plan.json`, `detail-plan.json`), a `design.json`
design record, an `l10n/<code>.json` sidecar per
translated language, and a `content/` directory of the map's own functions,
advancements, predicates, enchantments and tags, written as the game writes them.

Rooms come from a prefab library — Minecraft structure `.nbt` files plus JSON
metadata declaring their anchors, jigsaw sockets and lighting. Point `delvec` at
one with `--prefabs <dir>`.

| Command | What it does |
|---|---|
| `validate` | Schema and referential checks over all stages. |
| `names` | Every name a campaign's own `content/` files may use for a place, a box, a body or a score. |
| `analyze` | Reachability and dialogue deadlocks. |
| `build` | The full deterministic build. It runs again only the checks whose inputs moved since the last build; `--cold` runs every check, and `--look` builds the map for looking at with no check. |
| `fmt` | Rewrite authored JSON in canonical form; `--check` reports instead. |
| `schema` | Export a document's JSON Schema (`--stage` takes `1`–`7` or any stage by name — `world`, `npcs`, `classes`, `quest-plan`, `quests`, `dialogue`, `world-edits`, `geometry-brief`, `layout-graph`, `site-plan`, `detail-plan`, `design` — or `prefab-metadata`, `cameras`, `sculpt-form`, `content`, or `all`). |
| `l10n-inventory` | The translatable-string inventory as JSON. |
| `l10n-apply` | Write a language sidecar from a table of English → translation. |
| `metrics` | The metrics standard — player facts and building standards — as JSON. |
| `codes` | Every `DW` code this binary declares, one JSON object per line. |
| `allocation` | The frame, datum, seams and owed anchors a site plan hands one place. |
| `detail` | Detail a place inside its allocation: bind, expand, gate and freeze its piece. |
| `frames` | Draw every review frame of a build from the worlds it wrote, or one frame of a campaign's load world, each with its manifest. |
| `blocking-chart` | Per-elevation cutaway floor plans of every area. |
| `edit` | Replay the world-edit script, judging what each batch wrote and the world each effect-applied batch leaves. |
| `calibrate` | Turn a harvested rehearsal report into camera DSL patches. |
| `written-world` | Write the world the engine models at load as an Anvil save, with no server booted. |
| `textures` | One side-by-side sheet per `world.textures[]` row: vanilla's texture beside the campaign's. |
| `viewer` | One self-contained HTML page for one or more rooms or zones: a camera you drive, drawn from the game's own block models and textures. |
| `palette` | The per-blockstate colour and shape table a room is built from, as JSON. |
| `panorama` | One oblique exterior frame of the placed areas — the storybook shot. |
| `cameras` | A frame per showcase camera the campaign's `design/cameras.json` states. |
| `place-camera` | Write one row of `design/cameras.json`: a hand-placed pose, an estimate, or a deletion. |
| `contact-sheet` | Many candidate renders laid out on one page to choose from. |
| `grammar` | Prefab authoring from a rule program: `list`, `show`, `check`, `expand`, `coverage`, `audit`; and what a place author plans with: `survey` (what the engine says of a drawn voxel model) and `blocks` (the blocks a place may write). |
| `prefab` | Prefab admission: `audit`, `seating`, `anchors`, `socket`, `resolve-jigsaw`, `anchor`, `planes`, `lighting`, `catalog`, `gallery`, `curate`, `curate-merge`. |
| `sculpt` | Sculpt a piece from a form document: a body stated as implicit solids over its own ground. |
| `schem` | `convert` a Sponge schematic into a structure template. |
| `harvest` | Turn a playtest server log into `playtest-report.json`, plus the rehearsal and camera reports its stamps carry. |
| `render` | GPU renders through your own GPU: `piece`, `batch`, and the texture `fidelity-gate`. |
| `rig` | `describe` an assembly's rig: its parts, and every clip with its length and last-frame footprint. |
| `trial` | Run each stated play of the map's own content on the pinned server with a test player, and keep each verdict. |

The render commands read textures from your own Minecraft client jar, which is
never downloaded, bundled or redistributed by this tool. Point them at it with
`--textures <jar>`, or set `DELVEWRIGHT_CLIENT_JAR`.

Every problem is reported as a stable `DW####` code with its kind, the stage,
and a path into the document. `--json` writes one JSON object per diagnostic,
one per line. Exit codes: `0` clean, `1` validation failure, `2` analysis
failure, `3` build failure, `≥10` internal error. A code's kind alone decides
what it does: an invalid input, a danger, a fault of the engine's own, harm a
player cannot see, and a claim the map makes refuse; a report is written to
`validation/craft-report.json` and the build goes on, unless the map's
`world.json` declares the intent the report is about (`delvec schema --stage
world` lists them).

Every `.mcfunction` line the build ships, emitted or written by hand, is checked
against the vendored 1.21.11 Brigadier command tree, so a misspelled command,
a wrong argument count or a bogus subcommand path fails the build rather than
the server.

## As a library

The same crate is the engine as a library: `delvec::compiler` is the compiler
behind the verbs above, and `grammar`, `sculpt`, `schem`, `admit`,
`orchestrator`, `render` and `trial` are the modules behind the other subcommands. The campaign format is
[`delvewright-dsl`](https://crates.io/crates/delvewright-dsl):

```toml
[dependencies]
delvec = "1.19"
```

```rust
use delvec::compiler::{DELVEC_VERSION, DSL_VERSION, MC_VERSION};
```

## Compatibility

- **Minecraft**: Java Edition 1.21.11. Output targets that version and no other.
- **Campaign format**: `dsl_version` `0.94.0`, the one number this engine accepts.
- **Rust**: 1.97.1 or newer.
- The binary is self-contained: no JVM, no runtime dependencies.

## Documentation

- [Compiler reference](https://github.com/stellarfeline/delvewright/blob/main/docs/reference/compiler.md)
  — the CLI contract, the DSL surface stage by stage, how each verb is emitted,
  and the complete `DW####` catalogue.
- [`delvewright-dsl`](https://crates.io/crates/delvewright-dsl) — the campaign
  format's types and JSON Schemas.
- [Project repository](https://github.com/stellarfeline/delvewright).

## Licence

GPL-3.0-or-later.
