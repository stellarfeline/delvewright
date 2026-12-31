English · [简体中文](README.zh-CN.md)

# Delvewright

**Delvewright is an AI Minecraft adventure map generator: it turns a creative prompt into a story-driven RPG dungeon for one to four friends — a vanilla datapack with quests and NPCs — and proves by machine that it can be finished before it is handed over.**

![Hometide as Delvewright built it: the harbour town of Kelderby from the water, its castle on the mountain and its lighthouse on the point](docs/media/hometide/01-town-from-the-sea.jpg)

The picture is a frame of the built world, the figures posed and the colours graded, drawn by [Lumenwright](https://github.com/stellarfeline/lumenwright) with Minecraft's own textures; in the game it looks like vanilla Minecraft unless you add a shader or a resource pack of your own.

**[Inside Hometide](docs/media/hometide/README.md)** — the quay, the lighthouse, the main street, the forge, the dance floor and the long table on the square. **[More campaigns](docs/media/README.md)**: Vesperhold, The Treehouse Camp and Doune Castle.

Delvewright automates the tedium and the verification, not the design: it stops and waits for you to approve the design, hands you the finished delve to play, and when it refuses something it names what to change instead of changing it.

**Play it now:** join `dw-premiere.stellarfeline.ca:25665` from a Minecraft Java 1.21.11 client, and accept the resource-pack prompt when you join. The server runs Hometide, the town in the picture: the festival is short of hands, and supper is at the long table. Another server, `minecraft.stellarfeline.ca`, runs Vesperhold, a souls-like castle. Each server throws its world away and builds it again once everybody has been gone for a while, 30 minutes for Hometide and 15 for Vesperhold.

## Get started

In [Claude Code](https://claude.com/claude-code):

```
/plugin marketplace add stellarfeline/delvewright
/plugin install delvewright@delvewright
/delvewright:new-delve a guided tour of a real castle, nine rooms, no combat
```

The first run sets up its own toolchain. After that it stops for you twice: once before it starts, in one message asking only what your prompt leaves open — the kind of story when the prompt is thin, which languages the delve is playable in, and a key for the image service that draws the design reference (Google Gemini or Ideogram) or for the translation service when your machine has none — and once to ask whether the design is right. It does the rest. The first time you play it is the finished first version. What arrives is the campaign's documents, a spoiler-free storybook, and one command that builds, checks and serves the delve on `localhost:25565`. It needs git, Python 3.11 or newer, and Docker with Compose v2 ([everything the first run checks](.claude/skills/delvewright/skills/new-delve/references/init.md)).

## How it works

```mermaid
flowchart TD
    P(["your prompt"]) --> S["world · NPCs · classes · quest plan<br/>schema-checked JSON documents"]
    S --> G{{"the design gate<br/>you say yes"}}
    G --> Q["quests · dialogue"]
    Q --> B["delvec build<br/>validate · analyze · compile"]
    B -->|"refused: a DW code names what to change"| Q
    B --> L["the ladder<br/>PackTest · a bot plays it"]
    L -->|"red goes back to the documents"| Q
    L --> I(["a delve image<br/>one docker run, and friends join"])
```

The whole line, box by box, with every tool it runs: [how it works, end to end](docs/how-it-works.md).

The agent writes the campaign: its documents, and files in the game's own form for anything the campaign keeps to itself. The compiler checks both and writes the rest of the datapack, and nobody edits its output. The campaign is the artifact of record — the same campaign and the same seed rebuild the same bytes. [What each check printed for the town above](#why-you-can-trust-it).

## Why you can trust it

Every rung below ran on **[Hometide v1.0.0](https://github.com/stellarfeline/delvewright-campaigns/releases/tag/release/hometide/v1.0.0)**, the town in the picture, in its [release run](TODO-RUN(run-url)) (`delvec` 1.21.1, engine revision `68df66c`, Minecraft 1.21.11). What each printed is quoted.

- **Static analysis.** Inside `delvec build`, before a byte is written: every document validates against its schema, every quest and dialogue path is walked, and a failure is a refusal with a named `DW` code. Hometide: the build exited 0, having walked TODO-RUN(state-path-steps) steps of story state and examined TODO-RUN(objectives) objectives, with TODO-RUN(advisories) advisories, which report and refuse nothing.
- **Every command checked.** Every emitted `.mcfunction` line is parsed against the pinned 1.21.11 command tree inside the same build. It prints no count.
- **PackTest.** The datapack's mechanisms, tested on a real server: `TODO-RUN(packtest-count) GAME TESTS COMPLETE IN TODO-RUN(packtest-minutes) min` — `All TODO-RUN(packtest-count) required tests passed :)`.
- **A bot plays it.** A mineflayer bot joins the shipped server and plays the critical path to the end: `critical path 'hometide' PASSED`, over TODO-RUN(bot-steps) steps, with TODO-RUN(bot-findings) advisory findings. It takes one route through the story and does not try every choice.
- **The server log.** `shipped server log is error-free.`
- **Determinism.** Same documents and same seed, byte-identical output. The published image, `ghcr.io/stellarfeline/delve-hometide:v1.0.0`, carries its datapack's digest as a label, `datapack-sha256=TODO-RUN(datapack-sha256)`, so anyone who rebuilds can compare. On every pull request that changes the engine, CI builds a generated campaign on Linux and on macOS and refuses if one byte differs.

What each rung proves, and what it does not: [what each gate actually proves](docs/reference/skill-workflow.md#4-what-each-gate-actually-proves).

## The map

Every map is a site plan, designed whole-first — a geometry brief, a layout graph, then every place's box, datum and seams, and what fills the ground between them — and walked as a blockout before any place is detailed. Each place is then one piece that draws its own walls, roof and ground inside the frame the plan hands it, written by the box-split grammar from a rule program; a map that is one building is a plan of one box. Hometide, the town above, is a plan of 131 places in a region 588 × 830 blocks across and 206 high, one piece to a place. Light is placed while a room is designed, and a map that declares play happens in the light is refused for reachable floor that measures dark (`DW0210`). Every scene is drawn from the world the build writes and reviewed against the concept image it answers.

Read on: [placing the map](.claude/skills/delvewright/skills/new-delve/references/placement.md) · [one map route](docs/adr/0032-one-map-route.md) · [the map is planned before it is built](docs/adr/0022-the-map-is-planned-before-it-is-built.md) · [the grammar](docs/reference/grammar.md) · [admitting a piece](docs/reference/prefab-procedure.md) · [interior lighting](docs/reference/interior-lighting.md) · [visual review](.claude/skills/delvewright/skills/new-delve/references/visual-review.md)

## The story

A campaign is written in stages, each a schema-checked JSON document conditioned on the ones before it: the world, its NPCs, the classes and their gear, a quest plan, then quests and dialogue. Dialogue is written as branching options when the delve is made; nothing in a shipped delve calls a model. A campaign that declares story forks has every branch proven on its own path and played in its own fresh world. Player-facing text is written in English, and translations ship beside it and follow the player's client language.

Read on: [the DSL, stage by stage](docs/reference/compiler.md) · [writing the story](.claude/skills/delvewright/skills/new-delve/references/story.md) · [what a quest can do](.claude/skills/delvewright/skills/new-delve/references/quest-capabilities.md) · [branch-complete verification](docs/specs/spec-0025-branch-complete-verification.md) · [translation](docs/reference/i18n.md)

## Design decisions

- [Architecture decision records](docs/adr/README.md) — why everything is the way it is.
- [Specs](docs/specs/README.md) — one per feature, each with machine-checkable acceptance criteria.
- [The constitution](CLAUDE.md) — the rules every change to this repository obeys.
- [The gallery](gallery/README.md) — the engine's own campaign: one instance of every surface the DSL declares, built on every pull request that can reach it.
- [The tool inventory](docs/reference/tools.md) · [the compiler reference](docs/reference/compiler.md) · [the roadmap](docs/ROADMAP.md)

| path | what lives there |
|---|---|
| [`crates/`](crates) | the Rust workspace: `dsl`, the campaign format, and `delvec`, the one binary every creator-facing capability is a subcommand of |
| [`.claude/skills/delvewright/`](.claude/skills/delvewright) | the Claude Code plugin and its `/new-delve` page |
| [`gallery/`](gallery) | the engine's own campaign |
| [`harness/`](harness) | the mineflayer bot |
| [`packtest/`](packtest) | PackTest templates |
| [`validation/`](validation) | the Docker Compose rig that local checks, CI and releases share |
| [`docs/`](docs) | decision records, specs and the live reference |

[![delvec on crates.io](https://img.shields.io/crates/v/delvec?logo=rust&label=delvec)](https://crates.io/crates/delvec) [![delvewright-dsl on crates.io](https://img.shields.io/crates/v/delvewright-dsl?logo=rust&label=delvewright-dsl)](https://crates.io/crates/delvewright-dsl)

## Licence

Code: [GPL-3.0-or-later](LICENSE). Campaigns ship separately, from the [content repository](https://github.com/stellarfeline/delvewright-campaigns), under CC BY-SA 4.0. Every adopted library and ported algorithm: [acknowledgements](docs/ACKNOWLEDGEMENTS.md).

NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT.
