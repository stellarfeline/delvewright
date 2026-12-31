[English](README.md) · 简体中文

# Delvewright

**Delvewright 是一个 AI Minecraft 冒险地图生成器：它把一个创意提示变成一座供一到四位朋友游玩的、由故事驱动的 RPG 地牢——一个带任务与 NPC 的原版数据包——并在交付之前由机器证明它能被通关。**

![Delvewright 建成的《归潮节》：从海上看海港小镇窖湾，山上是古堡，海角上是灯塔](docs/media/hometide/01-town-from-the-sea.jpg)

这张图取自建成的世界，人物摆过姿势，画面调过色，由 [Lumenwright](https://github.com/stellarfeline/lumenwright) 用 Minecraft 自己的贴图画出；在游戏里，它就是原版 Minecraft 的样子，除非你自己另装了光影或资源包。

**[走进《归潮节》](docs/media/hometide/README.zh-CN.md)** —— 码头、灯塔、大街、铁匠铺、舞池，还有广场上的长桌。**[更多战役](docs/media/README.zh-CN.md)**：维斯珀堡、树屋营地、杜恩城堡。

Delvewright 自动化的是繁琐的劳动和验证，而不是设计：它会停下来等你认可设计，最后把完成的 delve 交到你手里去玩；当它拒绝某样东西时，它会指明该改什么，而不是替你去改。

**现在就来玩：** 用 Minecraft Java 1.21.11 客户端加入 `dw-premiere.stellarfeline.ca:25665`，进入时接受资源包提示。服务器上运行的是《归潮节》，也就是图中这座小镇：过节正缺人手，忙完了上长桌吃饭。另一台服务器 `minecraft.stellarfeline.ca` 运行的是魂系城堡维斯珀堡。人都走光一阵子之后，服务器会丢掉这个世界，重新建一个：《归潮节》是 30 分钟，维斯珀堡是 15 分钟。

## 开始使用

在 [Claude Code](https://claude.com/claude-code) 中：

```
/plugin marketplace add stellarfeline/delvewright
/plugin install delvewright@delvewright
/delvewright:new-delve a guided tour of a real castle, nine rooms, no combat
```

第一次运行会自行搭建工具链。之后它只停下来等你两次：开工前一次，用一条消息问清你的提示里没定下的事——提示太简短时问你想要什么样的故事，问这个 delve 要支持哪些语言，机器上没有密钥时再要一把绘图服务（Google Gemini 或 Ideogram）或翻译服务的密钥；设计画好后再一次，问你设计对不对。其余的都由它完成。你第一次玩到的，就是完成的第一版。最终交付的是这个 campaign 的文档、一份不剧透的 storybook，以及一条命令：构建、检查并在 `localhost:25565` 上运行这个 delve。它需要 git、Python 3.11 或更新版本，以及带 Compose v2 的 Docker（[第一次运行检查的全部内容](.claude/skills/delvewright/skills/new-delve/references/init.md)）。

## 工作原理

```mermaid
flowchart TD
    P(["你的提示"]) --> S["world · NPCs · classes · quest plan<br/>经过 schema 检查的 JSON 文档"]
    S --> G{{"设计关卡<br/>由你说“可以”"}}
    G --> Q["quests · dialogue"]
    Q --> B["delvec build<br/>validate · analyze · compile"]
    B -->|"被拒绝：DW 代码指明该改什么"| Q
    B --> L["验证阶梯<br/>PackTest · 机器人通关"]
    L -->|"红灯回到文档"| Q
    L --> I(["一个 delve 镜像<br/>一次 docker run，朋友们即可加入"])
```

整条流水线逐个方框展开、点名它运行的每一个工具：[从头到尾如何运作](docs/how-it-works.zh-CN.md)。

智能体写的是 campaign 本身：它的文档，以及 campaign 自己独有的东西——这部分直接用游戏自己的文件格式来写。两者都由编译器检查，datapack 的其余部分由编译器生成，没有人会编辑它的输出。campaign 是记录在案的产物——同样的 campaign 加同样的种子，重新构建出同样的字节。[每项检查为上面这座小镇打印了什么](#为什么可以信任它)。

## 为什么可以信任它

下面每一级都在 **[《归潮节》（Hometide）v1.0.0](https://github.com/stellarfeline/delvewright-campaigns/releases/tag/release/hometide/v1.0.0)**——图中这座小镇——的 [release 运行](TODO-RUN(run-url))中跑过（`delvec` 1.21.1，引擎修订 `68df66c`，Minecraft 1.21.11）。每一级打印的内容原样引用。

- **静态分析。** 在 `delvec build` 内部、写出任何字节之前：每份文档都按其 schema 校验，每条任务与对话路径都被走一遍，失败即拒绝，并给出具名的 `DW` 代码。《归潮节》：构建以 0 退出，走过了 TODO-RUN(state-path-steps) 步故事状态，检查了 TODO-RUN(objectives) 个目标，给出 TODO-RUN(advisories) 条提示；提示只作报告，不会拒绝构建。
- **每条命令都被检查。** 每一行生成的 `.mcfunction` 都在同一次构建中按固定版本 1.21.11 的命令树解析。它不打印计数。
- **PackTest。** 在真实服务器上测试 datapack 的各项机制：`TODO-RUN(packtest-count) GAME TESTS COMPLETE IN TODO-RUN(packtest-minutes) min` —— `All TODO-RUN(packtest-count) required tests passed :)`。
- **机器人通关。** 一个 mineflayer 机器人加入发布的服务器，把关键路径玩到结束：`critical path 'hometide' PASSED`，共 TODO-RUN(bot-steps) 步，有 TODO-RUN(bot-findings) 条提示。它只走故事里的一条路线，不会把每个选择都试一遍。
- **服务器日志。** `shipped server log is error-free.`
- **确定性。** 同样的文档、同样的种子，输出逐字节相同。发布的镜像 `ghcr.io/stellarfeline/delve-hometide:v1.0.0` 带有其 datapack 摘要作为标签，`datapack-sha256=TODO-RUN(datapack-sha256)`，任何重新构建的人都可以比对。对本仓库每个改动引擎的 pull request，CI 都会在 Linux 和 macOS 上构建一个生成的 campaign，只要有一个字节不同就拒绝。

每一级证明了什么、没有证明什么：[每道关卡实际证明了什么](docs/reference/skill-workflow.md#4-what-each-gate-actually-proves)。

## 地图

每张地图都是一份 site plan，先整体后局部：先是 geometry brief，再是 layout graph，然后是每个地点的包围盒、基准面和接缝，以及地点之间的地面由什么填充；在任何地点细化之前，先作为 blockout 走一遍。之后每个地点就是一个 piece，在规划交给它的框里画出自己的墙、屋顶和地面，由 box-split 语法根据规则程序写出；只有一栋建筑的地图，就是只有一个包围盒的规划。上图的小镇《归潮节》是一份有 131 个地点的规划，占地 588 × 830 格，高 206 格，一个地点一个 piece。光照在设计房间时就放好；地图只要声明“游戏在光亮中进行”，构建就会拒绝测得昏暗的可到达地面（`DW0210`）。每个场景都从构建写出的世界里画出来，并对照它所回应的概念图进行审查。

延伸阅读：[摆放地图](.claude/skills/delvewright/skills/new-delve/references/placement.md) · [唯一的地图路线](docs/adr/0032-one-map-route.md) · [地图先规划后建造](docs/adr/0022-the-map-is-planned-before-it-is-built.md) · [语法](docs/reference/grammar.md) · [收录一个 piece](docs/reference/prefab-procedure.md) · [室内照明](docs/reference/interior-lighting.md) · [视觉审查](.claude/skills/delvewright/skills/new-delve/references/visual-review.md)

## 故事

campaign 分阶段编写，每个阶段都是一份经过 schema 检查、以前面各阶段为条件的 JSON 文档：世界、NPC、职业及其装备、任务规划，然后是任务和对话。对话在制作 delve 时就写成分支选项；发布的 delve 中没有任何东西调用模型。声明了故事分叉的 campaign，每条分支都沿自己的路径单独证明，并在各自全新的世界里玩一遍。面向玩家的文本用英文书写，译文随附发布，并跟随玩家客户端的语言。

延伸阅读：[DSL，逐阶段](docs/reference/compiler.md) · [编写故事](.claude/skills/delvewright/skills/new-delve/references/story.md) · [任务能做什么](.claude/skills/delvewright/skills/new-delve/references/quest-capabilities.md) · [分支完备验证](docs/specs/spec-0025-branch-complete-verification.md) · [翻译](docs/reference/i18n.md)

## 设计决策

- [架构决策记录](docs/adr/README.md) —— 一切为何如此。
- [规格](docs/specs/README.md) —— 每个功能一份，每份都带可机器检查的验收标准。
- [宪章](CLAUDE.md) —— 对本仓库的每次改动都要遵守的规则。
- [画廊](gallery/README.md) —— 引擎自己的 campaign：DSL 声明的每种能力各有一个实例，每个能触及它的 pull request 都会构建。
- [工具清单](docs/reference/tools.md) · [编译器参考](docs/reference/compiler.md) · [路线图](docs/ROADMAP.md)

| 路径 | 内容 |
|---|---|
| [`crates/`](crates) | Rust 工作区：`dsl`，campaign 格式；以及 `delvec`，面向创作者的每项能力都是这一个二进制的子命令 |
| [`.claude/skills/delvewright/`](.claude/skills/delvewright) | Claude Code 插件及其 `/new-delve` 页面 |
| [`gallery/`](gallery) | 引擎自己的 campaign |
| [`harness/`](harness) | mineflayer 机器人 |
| [`packtest/`](packtest) | PackTest 模板 |
| [`validation/`](validation) | 本地检查、CI 和发布共用的 Docker Compose 环境 |
| [`docs/`](docs) | 决策记录、规格和实时参考 |

[![delvec on crates.io](https://img.shields.io/crates/v/delvec?logo=rust&label=delvec)](https://crates.io/crates/delvec) [![delvewright-dsl on crates.io](https://img.shields.io/crates/v/delvewright-dsl?logo=rust&label=delvewright-dsl)](https://crates.io/crates/delvewright-dsl)

## 许可

代码：[GPL-3.0-or-later](LICENSE)。campaign 从[内容仓库](https://github.com/stellarfeline/delvewright-campaigns)单独发布，采用 CC BY-SA 4.0。每个采用的库和移植的算法：[致谢](docs/ACKNOWLEDGEMENTS.md)。

NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT.（非 Minecraft 官方产品。未经 Mojang 或 Microsoft 批准，亦与其无关。）
