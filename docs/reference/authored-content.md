# Content a campaign authors

This page is for the agent that writes a campaign's own content in the game's own form (spec-0144): what the engine admits, what it refuses and the repair, and, as its record half, what each row of the engine's tables rests on.

## A stack's components

Every item stack — a class kit entry, a `loot` fill, a `give-item`, a worn piece, a drop — takes `components`: a map from a component id of the pinned game to its value in the game's own JSON form (`{"rarity": "epic", "lore": [{"text": "Forged at the tide"}]}`). A key with no namespace is in `minecraft:`; `"!<id>": {}` removes a component the item has by default.

| Refused | Code | Repair |
|---|---|---|
| a key the pinned `data_component_type` registry does not hold | `DW1148` | write a component the game registers; the message names the nearest |
| `custom_name`, `enchantments`, `stored_enchantments`, `potion_contents`, `fireworks` | `DW1152` | write the stack's own field (`name`, `enchantments`, `contents`, `fireworks`) |
| a component of any class but `none` | `DW1149` | remove it; only what changes how a stack looks, sounds, reads or strikes is admitted |
| a removal whose value is not `{}`, a `null`, one component under two keys | `DW0100` | as the message says |

Admitted (class `none`): `banner_patterns`, `base_color`, `break_sound`, `custom_data`, `custom_model_data`, `damage_resistant`, `dyed_color`, `enchantable`, `enchantment_glint_override`, `item_model`, `item_name`, `lore`, `minimum_attack_charge`, `profile`, `rarity`, `repair_cost`, `swing_animation`, `tooltip_display`, `tooltip_style`, `trim`, `unbreakable`, `use_cooldown`, `weapon`.

What the engine checks is the key and its class. Whether the game accepts the value is judged by the pinned server: the generated class-apply PackTest asserts each authored component of a kit stack, as an exact item-predicate test, on the player handed it.

## Record: what each row of the component table rests on

`crates/delvec/data/item-components-1.21.11.tsv` classes the components of the pinned `data_component_type` registry (104 entries, `registries/data.min.json` of misode/mcmeta `1.21.11-summary`, sha256 `7efb184902cfef62b431bc9826ebcbcde2c23746e5624326ffcf922e15cf28f9`); a component with no row is `any`. 23 rows are entered, all `none`; 81 components are `any`.

**Read site** (U5, for these rows): the methods of the pinned server jar (sha256 `f83b8e093865806f931c7e34aae41b177d4c076335263dd124c75d6d65dd1726`) whose bytecode loads the component's `DataComponents` field, named through the pinned server mappings (sha1 `5621e9253f05fd57872bbe7f8ddf5f9a7d525955`), read by `tools/maintenance/read-component-readers.py` at the revision that adds this page (7,163 classes read; 102 of the 104 components have a reader; the output's sha256 is `ff21cb90a8b1b4b9af56ad1c72ec22c6152d2426db11ba6e48bb44bd6e8a0d0e`). A component is `none` when every reader shows, sounds, names or tunes a blow, and none moves, keeps alive, hands over or places anything a proof reads. `Items.<clinit>` and `Item$Properties.*` are the vanilla items' own defaults and are not listed. Every row agrees with the class spec-0144 §7 assigns it.

| Component | Readers in the pinned server jar | What they do |
|---|---|---|
| `banner_patterns` | `BannerBlockEntity.applyImplicitComponents`, `BannerBlockEntity.collectImplicitComponents`, `BannerDuplicateRecipe.assemble`, `BannerDuplicateRecipe.getRemainingItems`, `BannerDuplicateRecipe.matches`, `BlockLootSubProvider.createBannerDrop`, `CauldronInteraction.bannerInteraction`, `EntityEquipmentPredicate.captainPredicate`, `ItemStack.addDetailsToTooltip`, `LoomMenu.setupResultSlot`, `LoomMenu.slotsChanged`, `Raid.getOminousBannerInstance`, `SetBannerPatternFunction.run`, `ShieldDecorationRecipe.assemble`, `ShieldDecorationRecipe.matches` | the banner's and shield's drawing, the loom and the banner recipes, a placed banner's block entity (placing is a write of Space, refused to an adventure-mode player); nothing a proof reads |
| `base_color` | `ShieldDecorationRecipe.assemble`, `ShieldItem.getName` | a shield's name and its decoration recipe |
| `break_sound` | `LivingEntity.breakItem` | the sound `LivingEntity.breakItem` plays |
| `custom_data` | `ConversionType.<clinit>`, `CopyCustomDataFunction.lambda$run$3`, `CopyCustomDataFunction.run`, `Entity.applyImplicitComponent`, `Entity.applyImplicitComponents`, `Entity.get`, `NbtPredicate.matches`, `SetCustomDataFunction.run` | `NbtPredicate.matches`, the `custom_data` loot functions and an entity's components when it is made from the stack |
| `custom_model_data` | `SetCustomModelDataFunction.run` | the `set_custom_model_data` loot function; the client's model selection |
| `damage_resistant` | `ItemStack.canBeHurtBy` | `ItemStack.canBeHurtBy`: which damage the dropped item entity survives |
| `dyed_color` | `CauldronInteraction.dyedItemIteration`, `DyedItemColor.applyDyes`, `DyedItemColor.getOrDefault`, `ItemStack.addDetailsToTooltip` | the stack's tooltip and colour, and a cauldron washing the dye off the stack |
| `enchantable` | `EnchantmentHelper.getEnchantmentCost`, `EnchantmentHelper.selectEnchantment`, `ItemStack.isEnchantable` | the enchanting table's and the anvil's enchantability arithmetic |
| `enchantment_glint_override` | `ItemStack.hasFoil` | `ItemStack.hasFoil`, the glint |
| `item_model` | none | the client's model; on the server only the item's default components |
| `item_name` | `BlockLootSubProvider.createBannerDrop`, `EntityEquipmentPredicate.captainPredicate`, `Item.getName`, `Raid.getOminousBannerInstance`, `SetNameFunction$Target.component`, `VillagerTrades$TreasureMapForEmeralds.getOffer` | `Item.getName`, the stack's displayed name |
| `lore` | `ItemStack.addDetailsToTooltip`, `SetLoreFunction.run` | the stack's tooltip lines |
| `minimum_attack_charge` | `Player.cannotAttackWithItem` | `Player.cannotAttackWithItem`: a blow below the charge is not dealt; the engine's time-to-kill counts only fully charged blows (`compiler::combat`), so no swing it counts is removed |
| `profile` | `FillPlayerHead.run`, `ItemStack.addDetailsToTooltip`, `Mannequin.applyImplicitComponent`, `Mannequin.applyImplicitComponents`, `Mannequin.get`, `PlayerHeadItem.getName`, `SkullBlockEntity.applyImplicitComponents`, `SkullBlockEntity.collectImplicitComponents`, `VanillaBlockLoot.lambda$generate$209` | a head's displayed name and skin, and the profile a placed skull or a mannequin made from the stack takes (placing and summoning are writes of Space and Bodies, refused) |
| `rarity` | `BlockLootSubProvider.createBannerDrop`, `ItemStack.getRarity`, `Raid.getOminousBannerInstance` | `ItemStack.getRarity`, the name's colour |
| `repair_cost` | `AnvilMenu.createResult`, `GrindstoneMenu.removeNonCursesFrom` | the anvil's and the grindstone's repair cost |
| `swing_animation` | `ItemStack.getSwingAnimation` | `ItemStack.getSwingAnimation`, the arm's swing |
| `tooltip_display` | `BlockLootSubProvider.createBannerDrop`, `BundleItem.getTooltipImage`, `ChargedProjectiles.addProjectileTooltip`, `ItemStack.getTooltipLines`, `Raid.getOminousBannerInstance`, `ToggleTooltips.run` | the tooltip lines hidden and shown |
| `tooltip_style` | none | no reader in the server jar: the client's tooltip sprite |
| `trim` | `ItemStack.addDetailsToTooltip`, `SmithingTrimRecipe.applyTrim`, `SpawnArmorTrimsCommand.spawnArmorTrims`, `TrimPredicate.componentType`, `VanillaEquipmentLoot.trialChamberEquipment` | the armour's drawn trim and the smithing trim recipe |
| `unbreakable` | `ItemStack.addDetailsToTooltip`, `ItemStack.isDamageableItem` | `ItemStack.isDamageableItem`: the stack loses no durability |
| `use_cooldown` | `ItemCooldowns.getCooldownGroup`, `ItemStack.applyAfterUseComponentSideEffects` | the cooldown group and the cooldown a use starts |
| `weapon` | `ItemStack.hurtEnemy`, `ItemStack.postHurtEnemy`, `LivingEntity.getSecondsToDisableBlocking`, `ToolMaterial.applySwordProperties`, `ToolMaterial.applyToolProperties` | `ItemStack.hurtEnemy` / `postHurtEnemy` (the durability a hit costs) and `LivingEntity.getSecondsToDisableBlocking` |

## Record: one conversion serves every component (U6)

The three forms a stack is written in (a command's item argument, entity NBT, a loot table's `set_components`) are written from one conversion of the JSON value (`emit::stack::snbt_of`): an integer is an int (a long past an int's range) and any other number a double, whatever numeric type the component's codec reads. That rests on the game's codecs reading a number from whichever numeric tag carries it.

## What the pinned server says at load

The PackTest ladder boots the pinned 1.21.11 jar (Fabric and PackTest over it) on the build's datapacks, as the game's test server (`Started game test server` in its log), and that server logs what it refused at load. It is not the dedicated server a delve ships: it reads no `server.properties` and compiles every function at `owners`, so it loads a function a delve's server drops for its level (U3 below), and the load check never sees one. `tools/lib/load-check.sh` is the one reading of those lines; `validation/packtest-run.sh` runs it over every ladder's log, and `validation/load-check-plants.sh` hands the server one broken resource of each kind to prove it.

**Read site**: a boot of the gallery build with `validation/load-check-plants/` laid into `datapack/data/dwplant/`, its log recorded under `tools/tests/fixtures/load-check/`. The lines come from the game's loaders; the jar was not decompiled, so the wording is a reading of the server's output, held by `validation/load-check-plants.sh` on the pinned image.

| Line (colour codes removed) | What it means | Plant |
|---|---|---|
| `Failed to load <what> <id> - <reason>` | the resource was dropped; `<what>` is the game's own noun: `function`, `advancement`, `predicate`, `loot table`, `tag`, `tags/function` | a function with an unknown command; a function whose component value is out of range; a function tag holding unparseable JSON; an advancement with unparseable JSON and one with an unknown trigger; a predicate with an unknown condition; a loot table whose component value is out of range; a function tag, item tag, block tag and entity-type tag naming a value that does not exist |
| `<N> resources failed to load :(` then `   - <what> <id>` per resource | PackTest's recap of the same lines, after the suite; N joins the exit code, which is why a ladder with refused resources exits with a number that is also a failed-test count | the same |
| `>> Errors in element <id>:` under `Registry loading errors:` | a registry element did not parse; the server stops, no suite runs, no count | an enchantment with no required field |
| `Unbound values in registry ...: [<ids>]` | a tag of a registry (an enchantment tag) names a value the registry lacks; the server stops | an enchantment tag naming a missing value |
| `Failed to load vanilla datapack` | the pack set did not load; follows either registry line | both |

A tag of the item, block, entity-type or function registry naming a missing value is not fatal: the tag is dropped and the line names the tag, not the missing value. A tag of the enchantment registry is fatal and the line names the missing value, not the tag.

The loader's lines name the resource by its id, and the plants are named by their plant (`dwplant:function_bad_command`), so a line names the plant that caused it.

**What the binding is.** The load check prints the number of shipped resources it enumerated from the tree by kind, over the three datapacks the ladder mounts (`datapack`, `packtest-datapack`, `creator-datapack`), the server's own `Loaded N advancements`, and the server's `Loaded N tests` beside the test files the tree holds. It is red on a tree that ships no resource, on a kind directory holding no file, on a log that never reports `Loaded N advancements` (the server did not reach the load, so an empty list says nothing), and on a count of tests loaded that differs from the files shipped. Measured on the gallery build: 1,943 resources of 13 kinds, 433 of 433 tests, 1,668 advancements loaded; the count includes the game's own advancements, so it is stated and not compared.

## Readings owed to the load check

**U4 — the log lines a refused resource produces.** Established: the table above, by one plant per kind the spec admits (`function`, `tags/function`, `advancement`, `predicate`, `enchantment`, `tags/item`, `tags/block`, `tags/entity_type`, `tags/enchantment`) and a broken component in a command line and in a JSON resource. The plants are kept as `validation/load-check-plants/`. The baseline log of a clean boot holds other failure lines, which the rule must not read as a refusal of a resource: `Failed to load properties from file: server.properties`, `Failed to load eula.txt`, and the mannequin `Serialization errors` warning; the rule's pattern needs a `<namespace>:<path>` id followed by ` - `, and the recorded clean log is held to read as zero refusals.

**U3 — a command above the function level.** Established for the three moments, from the pinned server jar (sha256 `f83b8e093865806f931c7e34aae41b177d4c076335263dd124c75d6d65dd1726`, its bundled `brigadier-1.3.10.jar`, named through the server mappings of sha1 `5621e9253f05fd57872bbe7f8ddf5f9a7d525955`, read with `javap -c -p`), and from two boots of that jar with no mod and no network, which differ in `function-permission-level` alone.

| Moment | What the game does | Read site in the jar |
|---|---|---|
| parse | a node whose requirement the source fails is skipped, so to a source below its level the node is not in the tree: the line is `Unknown or incomplete command` at a root and `Incorrect argument for command` after `execute run` | `CommandFunction.parseCommand` calls `CommandDispatcher.parse` with the function library's compilation source and then `Commands.validateParseResults`; brigadier's `CommandDispatcher.parseNodes` continues past a child when `CommandNode.canUse` is false; `OpCommand.register` requires `Commands.hasPermission(LEVEL_ADMINS)` |
| load, a delve's server | the function is dropped whole: `Failed to load function <id>`, with the parse error and its line number | the compilation source carries the server's function level (`Commands.createCompilationContext`, handed `MinecraftServer.getFunctionCompilationPermissions`); `DedicatedServer` answers `DedicatedServerProperties.functionPermissions`, the key `function-permission-level` with the default `LevelBasedPermissionSet.GAMEMASTER`, and `server.Main` hands the same value to the first load |
| load, the game's test server | the function loads | `GameTestServer.getFunctionCompilationPermissions` returns `LevelBasedPermissionSet.OWNER`, and `GameTestServer.create` hands `OWNER` to the first load; no property is read |
| run | a plain line is parsed once, at load, into the chain the call executes. A macro line is not parsed at load: its text is kept with the compilation source and parsed at each call, so a macro line above the level loads, and a call of its function instantiates nothing: no line of that function runs, and the caller goes on | `FunctionBuilder.addMacro` builds a `MacroFunction.MacroEntry` holding the compilation source; `MacroEntry.instantiate` calls `CommandFunction.parseCommand` with it |

The two boots hold one datapack: `control` (`say`), `level2` (`gamemode adventure @a`), `op` (`say before`, `op Steve`), `stop` (`stop`), `ban` (`ban Steve`), `nested_op` (`execute run op Steve`), `macro_stop` (`say macro body before`, `$stop$(e)`, `say macro body after`) and `caller` (`say caller before`, `function dwplant:macro_stop {e:""}`, `say caller after`), with `control` and `caller` in the `load` tag.

| `function-permission-level` | Dropped at load | What the `load` tag ran |
|---|---|---|
| 2, the default | `op`, `stop`, `ban`, `nested_op` | `control`; `caller` before and after, and no line of `macro_stop`; the server keeps running |
| 4 | none | `control`; `caller` and every line of `macro_stop`; the server stops |

So spec-0144's statement holds on the server a delve ships, and does not hold on the server the ladder boots. Three things follow. The engine's static read of the tree's `permissions` is the only place a line above the level is refused before a player meets a missing function, for an emitted line as for an authored one. The load check above is silent about level by construction. A macro line above the level is never a load refusal on any server. The plants for this reading are not kept: vanilla behaviour is established once and is not a recurring check.

**U1 — the resource-location grammar.** Established from the same jar: `Identifier.validPathChar` admits `_`, `-`, `a` to `z`, `0` to `9`, `/` and `.`, and `Identifier.validNamespaceChar` the same without `/`. The path rule spec-0144 §2 states is that grammar.
