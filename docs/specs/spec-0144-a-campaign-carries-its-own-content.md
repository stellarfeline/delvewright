# spec-0144: A campaign carries its own content — a `content/` directory of the game's own resources, written as the game writes them, named instead of placed, judged by the one command-tree walk and the pinned registries, and refused only where it is invalid, acts on the server, or writes something a proof or the engine rests on

- **Status**: Proposed
- **Depends on**: ADR-0041 (Draft), whose first step this is, and the change to `CLAUDE.md` that ADR-0041's Consequences name. This spec is written to the constitution as that change leaves it: the forbidden zone "No raw mcfunction authored by an LLM" is replaced by "No authored write a claim rests on that is neither read, bounded nor stated, no authored write to the engine's own state, and no authored command that acts on the server instead of the world". Nothing here merges into `main` before that change is made.
- **Ground**: written against `main` at `983713ca1` (`dsl 0.89.0`), read for: `compiler::commands` (`CommandTree::validate_line`, `matches`, `effective_children`, `single_entity_violation`, the module's record of what drops a whole function), `crates/delvec/data/commands-1.21.11.json`, `crates/delvec/data/PROVENANCE.md`, `compiler::load` (`STAGE_FILES`, `OPTIONAL_FILES`, `LoadedCampaign`), `compiler::integrity` (`call_sites`, `check_tree`), `compiler::chain` (`line_cost`, `selector_fork`, `check`), `crates/dsl/src/stack.rs` (`Stack`, `STACK_FIELDS`, `for_each_stack`), `compiler/emit/stack.rs` (`components`, `command_suffix`, `nbt`, `loot_entry`), `crates/dsl/src/quest/effect.rs` (`QuestEffect`, `Guard`, `EffectAudience`), `crates/dsl/src/effects.rs` (`for_each_effect_root`), `crates/dsl/src/stealth.rs` (`StealthZone`, `PlaceRef`), `compiler/emit/coords.rs` (`box_selector_args`), `compiler/emit/effect.rs` (`body_selector`), `compiler/plan/mod.rs` (`Plan::namespace`), `tools/ci/gallery_units.py`, `docs/reference/stack-identity.md`, the `function-permission-level` record in `docs/reference/compiler.md`; ADR-0001, ADR-0005, ADR-0006, ADR-0011, ADR-0041 §4.1 to §4.3 and §8, spec-0039.
- **What it is for**: a reward sword that carries an enchantment the campaign wrote, with a sound and a spark of its own when it strikes; a side game that keeps its own score. Each of these was an engine round before a campaign could hold it. After this spec a campaign writes them as the game's own files, and the engine's part is to refuse what is broken or dangerous and to leave the rest alone.
- **Research**: no craft question is decided here. Every rule states whether it is **[read]** (from data the repository vendors or from the pinned summary it was extracted from, with the read site), **[authored]** (a decision of this spec) or **[unsupported]** (a statement about the pinned game that nothing in the tree establishes; §12 lists each with the round that owes its reading).
- **Numbers**: spec `0144`; `dsl_version` `0.90.0`; `DW1145` to `DW1152`, all eight used (§10).
- **Non-goals**: conditions, plays, trials and frames (ADR-0041 steps 2 to 4 and 6); any authored write to the world, a body, a holding or a harm; a body's `data`; the signal rule; reading the story from content; names inside JSON resources other than the campaign's own ids; the resource kinds §3 leaves out; a second namespace.

## 1. What a campaign holds **[authored]**

A campaign directory may hold one more thing beside its stage documents: a directory `content/`. A campaign without one builds as it does today, and its binding line (§9) states zero.

A file under `content/` sits at `content/<kind>/<path>.<ext>` and ships at `data/<ns>/<kind>/<path>.<ext>` in the player-facing datapack, where `<ns>` is the campaign's namespace (`Plan::namespace`, the campaign id). The namespace is not a directory of `content/`: a campaign cannot place a file in another namespace, so no file overrides one of the game's own or one of another pack's, and the refusal ADR-0041 §4.1 names for that is met by construction. Overriding a resource of the game (ADR-0041 §6 F5) stays impossible.

**Every file under `content/` is shipped or refused.** There is no ignore list: a file the copy would skip is `DW1145`, whatever its name.

## 2. The copy, and what determinism requires of it **[authored, under ADR-0006]**

- The loader reads `content/` recursively, refusing a symbolic link, and holds each file as campaign-relative path to bytes. Every file is a manifest input under its path, hashed as the stage documents are.
- A path is the game's: each segment of `<kind>/<path>` is drawn from `a-z`, `0-9`, `_`, `-`, `.` and `/` separates segments **[read: `Identifier.validPathChar` in the pinned jar; U1]**. Any other byte is `DW1145`. The rule also removes the one host difference a directory copy can have, two paths a case-folding file system holds as one.
- A file is UTF-8 with no byte-order mark and no carriage return. Anything else is `DW1145`. Nothing is normalised: the engine never rewrites what an author wrote, apart from names.
- Files are processed and written in ascending order of their path bytes, never in the order the host lists a directory.
- A function ships as its bytes with each name replaced by its expansion (§4). A JSON resource ships as its bytes with each `own` name replaced (§4); it is not re-serialised.
- The copy runs after emission and before the checks over the finished tree, so those checks (`DW0497`, `DW0495`, `DW0984`, and the mecha cross-check of ADR-0011) judge authored functions as they judge emitted ones.
- An authored resource whose shipped path the emitter also writes is `DW1150`, naming both. The engine's resource names are its own and are not a surface; the refusal is where a collision is learned.
- The double-compile test covers `content/` through the gallery, and one test of the loader hands it the same files in two listing orders and holds the two trees equal byte for byte.

## 3. The kinds `content/` holds, and how each is judged with no server

**[read]** The directories a 1.21.11 datapack loads are the `data/` directories of the pinned summary (`misode/mcmeta`, tag `1.21.11-summary` at `c976eb3b2cfcb9f205171527dec46b266afa3ac9`, the source `crates/delvec/data/PROVENANCE.md` records): `advancement`, `banner_pattern`, `cat_variant`, `chat_type`, `chicken_variant`, `cow_variant`, `damage_type`, `dialog`, `dimension`, `dimension_type`, `enchantment`, `enchantment_provider`, `frog_variant`, `instrument`, `jukebox_song`, `loot_table`, `painting_variant`, `pig_variant`, `recipe`, `structure`, `tag`, `test_environment`, `test_instance`, `timeline`, `trial_spawner`, `trim_material`, `trim_pattern`, `wolf_sound_variant`, `wolf_variant`, `worldgen`, `zombie_nautilus_variant`. The game ships no function, predicate or item modifier of its own, so those three directories are not in that listing; the emitter writes `data/<ns>/function/`, `data/<ns>/predicate/`, `data/<ns>/item_modifier/` and `data/<ns>/tags/entity_type/`, and the pinned server loads them on every PackTest run, which is the read site for those four spellings.

**[authored]** This step admits the kinds something admitted can invoke. A kind that nothing in this step can call, wear or read would ship inert, and each such kind enters with the step that gives it an invoker.

| Kind (directory under `content/`) | Extension | Admitted because | Judged statically by |
|---|---|---|---|
| `function` | `.mcfunction` | the `run` effect, another function, an advancement's reward, an enchantment's effect call it | §5, line by line |
| `tags/function` | `.json` | `function #…` calls it | each value is an authored function or an authored function tag |
| `advancement` | `.json` | the game grants it on a player's act, which is how content hears an event | `/criteria/*/trigger` is in the pinned `trigger_type` registry; `/parent` is an authored advancement; `/rewards/function` is an authored function; `/rewards/loot`, `/rewards/recipes` and `/rewards/experience` are writes of Holdings (`DW1149`) |
| `predicate` | `.json` | `execute if predicate`, a selector's `predicate=`, an enchantment's `requirements` read it | every object's `condition` is in the pinned `loot_condition_type` registry; a `reference` names an authored predicate |
| `enchantment` | `.json` | a stack's `enchantments` carries it (§7) | §6 |
| `tags/item`, `tags/block`, `tags/entity_type`, `tags/enchantment` | `.json` | a predicate, a selector or an enchantment reads it | each value is in that registry or is an authored resource of that kind; a `#` value is a pinned tag of that registry or an authored one |

Every other directory is `DW1145`, naming the kind and saying it is not admitted yet. Left out, with the reason each waits: `loot_table`, `item_modifier`, `damage_type`, `enchantment_provider` (their invokers are writes of Holdings or of Harm, which this step refuses whole); `dialog` (its actions hold commands a player runs, a second place a line is entered, and the engine's own talk is a dialog); `recipe` (crafting is a write of Holdings); `structure` and `worldgen` (a world's blocks arrive through prefabs, ADR-0004); `dimension`, `dimension_type`, `timeline`, `chat_type` (the world's rules are the engine's); `trial_spawner` (a write of Bodies); `test_environment`, `test_instance` (the validation layer's); the variant, pattern, song, instrument and trim registries (each draws or sounds through a resource-pack asset the format has no field for). This list is a debt against ADR-0041 §4.1, which names loot tables, item modifiers, damage types and dialogs as content a campaign holds; it is not a loosening of anything, since none of them is admitted today.

**What static judgement is, and what it is not.** The build proves, with no Minecraft process: the file is well-formed JSON (`DW1145`); each discriminator in the table is a value of its pinned registry and each reference to the campaign's own resources names one that ships (`DW1148`); no field the table classes as a write reaches the proof model (`DW1149`). It does not prove a resource's whole structure: the repository vendors no schema of the game's resource formats, and none is adopted here (ADR-0013 asks a verified licence first). Structure is judged by the pinned game, in §8.

**The pinned registries.** The registries this spec reads that the tree does not vendor yet (`trigger_type`, `loot_condition_type`, `data_component_type`, `enchantment_effect_component_type`, `enchantment_entity_effect_type`, `enchantment_location_based_effect_type`, `attribute`, `tag/item`, `tag/block`, `tag/enchantment`, and the registries the command tree's `registry` properties name) are extracted from `registries/data.min.json` of the same summary, whose SHA-256 `7efb184902cfef62b431bc9826ebcbcde2c23746e5624326ffcf922e15cf28f9` is already in `PROVENANCE.md` and was re-read for this spec. They land as one file with one extractor under `tools/maintenance/`, and every pinned registry, old or new, is answered through one entry point (`registry::pinned(name)`), which routes to the files the tree already holds for the registries it already holds. No registry is vendored twice.

## 4. Names

**[authored]** A position is the compiler's, solved from the seed, so authored content names things and never holds a coordinate. A name is `{{<kind>:<id>}}`.

| Kind | Id | Expands to | Resolved through |
|---|---|---|---|
| `pos` | `anchor/<id>` | three integers `x y z`: the anchor's point | the authority `DW0142` asks for existence (`AnchorProviders`) and the resolution `DW0360` seals for position |
| `box` | `anchor/<id>` with a region, `area/<id>`, `node/<id>` | six integers, the inclusive low corner then the high: what `fill`, `clone` and `if blocks` take | the anchor's region; for a place, the bounds `PlaceRef.place` reads |
| `within` | the ids `box` takes | selector arguments `x=…,y=…,z=…,dx=…,dy=…,dz=…` | `emit::coords::box_selector_args`, the one spelling of a box inside a selector |
| `body` | `npc/<id>`, `actor/<id>`, `wave/<id>` | a whole selector for that body or those bodies, through the tag the engine puts on them | the selector the emitter itself aims an effect at that body with; one function answers both, held by an agreement test over every body the gallery declares |
| `own` | `<path>` | `<ns>:<path>`: an id in the campaign's namespace, of whatever kind the position takes | `Plan::namespace` |

- `box` and `within` are two kinds because the two spellings differ and the author knows which the position takes; the compiler does not infer it from the surrounding text. ADR-0041 wrote one kind for both; its examples are corrected in the same branch (§13).
- `pos` of an anchor that is a region, and `box` of a point anchor, are refused: the kind states the shape and the object must have it.
- A name is recognised everywhere in an authored file, quoted strings included. `{{` therefore cannot stand in authored text for itself **[unsupported: that no grammar the pinned game parses needs `{{` outside a quoted string; U2]**; prose that wants the two characters writes them apart.
- In a JSON resource only `own` resolves, because only its expansion is something a JSON string holds. Any other kind there is refused in this step.
- **An unresolved name is `DW1146`**, raised at `delvec validate` at the file, line and column: an opening `{{` with no close, a kind outside the table, an id that names nothing or names a thing of another shape, a kind the file's format does not take. The message lists the nearest names the campaign offers. No name is left in a shipped file: a test greps the gallery's player tree for `{{` and finds none.
- Existence is judged at `delvec validate`, from the documents and the prefab library; coordinates are substituted at `delvec build`. The command-tree walk of §5 runs at validate on the line with each name replaced by a stand-in of its own shape, and again on the shipped line.

**`delvec names <campaign> [--prefabs <dir>] [--json]`** prints every name the campaign offers, for the authoring agent, so a name is handed and never typed. One row per name, in ascending order of its text: the name as it is written, the shape it expands to in words, and where the thing it names is declared (document and pointer, or prefab and anchor). It prints no coordinate: a coordinate is a derivation, and printing one invites typing it. `own` rows list every file `content/` holds, by kind. It reads what `delvec validate` reads and runs no placement. `--json` is the same rows as an array.

## 5. A function, judged line by line

### 5.1 One walk **[authored, under "one question, one implementation"]**

`CommandTree` answers one question for every command line the build ships, emitted or authored: how does the pinned tree parse it. `CommandTree::parse_line` returns every parse of a line; a parse is a list of clauses; a clause is the path of tree nodes from the root, or from the target of a redirect, to the node where the line ends, redirects or runs another command, with the tokens each node took. `validate_line` is `parse_line` with the parse discarded, and no second matcher exists. Four things read a parse and nothing reads a line's text for them:

- **validity**, including two facts the tree carries that the walk does not read today **[read: `commands-1.21.11.json`]**: each root's `permissions` level, and the five inner nodes that carry one (`datapack create`, `debug function`, `random reset`, and the two `sequence` nodes of `random`). A delve's server compiles a function at `function-permission-level`, which no path of the build writes and which is the game's default, 2 **[read: `DedicatedServerProperties` in the pinned jar; the world-settings record in `docs/reference/compiler.md`]**, spelled `gamemasters` by the tree. To a source at that level a node that asks `admins` or `owners` is not in the tree, so the line does not parse and the server drops the whole function, as it does for any parse failure **[read: U3]**. The server the PackTest ladder boots is the game's test server, which compiles every function at `owners` and loads the same function **[read: U3]**: no layer after this walk sees such a line, and the permission read is its only judge, for an emitted line as for an authored one;
- **ids**: each argument whose parser names a registry (`minecraft:resource`, `resource_key`, `resource_or_tag` with their `registry` property; `block_state`, `block_predicate`, `item_stack`, `item_predicate`, `particle`, `function`, `loot_predicate`, and a selector's `type=`, `predicate=`) is held to that pinned registry or to the campaign's own resources of that kind;
- **writes**: §5.2;
- **the finished tree's own checks**: the call sites `DW0497` closes, the score reads `DW0495` closes and the forks `DW0984` counts are taken from the parse. `integrity::call_sites`, the score-read scan and `chain::line_cost` stop reading text, because authored text is not shaped by the emitter and a private scan of it reads a `function` inside a quoted string as a call.

Where a line has more than one parse (`teleport @s 5 65 2` has two), each is judged and the most adverse judgement stands. A macro line is judged on its text as `validate_line` judges it today, the permission read included: the game parses a macro line when the function is called and not at load, at the same level, so a macro line above the level loads and then stops its whole function from running at every call **[read: U3]**, and only this walk refuses it. An argument that decides a write's target and holds `$(` is not a literal, and the write is refused (`DW1149` or `DW1150`, by its class).

The agreement test: one generated corpus of lines, the gallery's whole emitted tree and the gallery's authored functions together, is asked of the emitter's check and of the authored check, and any line the two answer differently is red.

### 5.2 The write-class table **[authored; its rows are §12's debt]**

`crates/delvec/data/command-writes-1.21.11.tsv` gives every clause of the pinned tree a class. A row is a path of node names, a class, and, for a store, the argument that names it. A clause takes the class of the longest row that is a prefix of its path.

| Class | What a clause of it writes | In this step |
|---|---|---|
| `none` | nothing the proofs or the engine hold: what is shown, said, heard or drawn; a query; control flow | admitted |
| `store` | one named store the engine and the content share by name: a score, a tag, a bossbar, a command storage, an advancement, a stopwatch | admitted when the name is a literal and is the content's own (§5.3); otherwise `DW1150` |
| `call` | nothing itself; it runs a function now or later | admitted when it names an authored function or function tag; anything else is `DW1148`, whose message says a function calls only the campaign's own |
| `space`, `bodies`, `holdings`, `harm` | that fact of the proof model (ADR-0041 §2) | `DW1149` |
| `engine` | a rule of the world the engine sets and its proofs read | `DW1150` |
| `server` | the server and not the world | `DW1151` |
| `any` | unknown: it may write every fact | `DW1149` |

**`any` is the class of every clause no row reaches**, so the table is total by construction and an unmeasured path is never read as harmless. In this step `any` is refused, which is why the rows below cover every root: ADR-0041's rule that an unmeasured thing is never a reason to refuse its use is met by measuring, and comes into its own in step 6, where `any` inside a frame is bounded and not refused.

**The test that holds the table to the pinned tree** enumerates the clause ends from `commands-1.21.11.json` (every node that is executable, redirects, or is a `run` leaf) and asserts: each resolves to a row or to `any`; every row is a path the tree holds, so a row that names nothing is red; the count of clause ends resolved by a row and the count left to `any` are printed with the denominator, and the second is zero. Measured for this spec at `983713ca1`: 90 roots, 1,273 executable nodes, 1,345 clause ends; numbers to verify.

**The starting assignment, by root.** A root with one class lists no sub-path.

- `none`: `help`, `list`, `locate`, `me`, `msg`, `tell`, `w`, `say`, `teammsg`, `tm`, `tellraw`, `title`, `particle`, `playsound`, `stopsound`, `seed`, `version`; `random value` and `random roll` with no sequence; `attribute … get` and `attribute … base get`; `data get`; `time query`; `gamerule <rule>` with no value; `difficulty` with no value; `worldborder get`; `forceload query`; `experience query`; `tag … list`; `team list`; `scoreboard objectives list`, `scoreboard players list` and `scoreboard players get`; `bossbar list` and `bossbar get`; `datapack list`; `execute` with every clause of `align`, `anchored`, `as`, `at`, `facing`, `in`, `on`, `positioned`, `rotated`, `if` and `unless`; `return` with a value or `fail`.
- `store`: `scoreboard objectives add`, `remove` and `modify` (the objective); `scoreboard players set`, `add`, `remove`, `enable`, `operation`, `display`, and `reset` with an objective (the objective; for `operation`, the target's); `execute store … score` (the objective); `tag … add` and `remove` (the tag); `bossbar add`, `remove` and `set` and `execute store … bossbar` (the id); `data merge`, `modify` and `remove` on `storage` and `execute store … storage` (the id); `advancement grant` and `revoke` with `only`, `from`, `through`, `until` (the advancement); `stopwatch` (the id); `trigger` (the objective).
- `call`: `function`, `schedule function`, `schedule clear`, `return run`, `execute … run`.
- `space`: `setblock`, `fill`, `clone`, `place`, `fillbiome`; `data` writes and `execute store` on `block`.
- `bodies`: `summon`, `execute summon`, `teleport`, `tp`, `rotate`, `ride`, `spreadplayers`, `effect`, `attribute` writes, `spectate`; `data` writes and `execute store` on `entity`.
- `holdings`: `give`, `clear`, `item`, `loot`, `enchant`, `recipe`, `experience` and `xp` writes.
- `harm`: `damage`, `kill`.
- `engine`: `gamerule` with a value, `difficulty` with a value, `defaultgamemode`, `gamemode`, `time set` and `time add`, `weather`, `worldborder` writes, `forceload add` and `remove`, `setworldspawn`, `spawnpoint`, `team` writes (a body is on one team, and the engine keeps one), `scoreboard objectives setdisplay` (the sidebar is the engine's), `scoreboard players reset` with no objective, `advancement … everything`, `dialog`, `waypoint`, `random reset`.
- `server`: `datapack` writes, `reload`, `test`, `fetchprofile`.
- above the pinned function level, so invalid before any class is asked (`DW1147`): `ban`, `ban-ip`, `banlist`, `debug`, `deop`, `jfr`, `kick`, `op`, `pardon`, `pardon-ip`, `perf`, `publish`, `save-all`, `save-off`, `save-on`, `setidletimeout`, `stop`, `tick`, `transfer`, `whitelist`. Each still takes the row `server`. The two refusals are independent and neither rests on the other: `DW1147` is validity and rests on the level, because a delve's server drops the function that holds the line; `DW1151` is danger and rests on the row, whatever level a host sets its server to. A line both reach is `DW1147`, since a line with no parse at the pinned level has no clause to class.

### 5.3 The engine's own state, and the content's own **[authored]**

A store is the content's own when its name is not the engine's. The engine's names are answered by one function, `compiler::reserved`, from two things: the prefixes the emitter writes under (`dw.` for an objective, `dw_` for a tag, a team and a top-level key of a stack's `custom_data`, the namespace `dw` for a storage or a bossbar) **[read: the constants and literals a search of `compiler::emit` finds; the test below is what holds every one]**, and every store name some emitted line of this build names, taken from the parse of the emitted tree. A namespaced store of the content's is in the campaign's namespace; any other namespace is `DW1150`. So the engine's state is whatever the engine writes, computed from what it wrote, and no list of its internals is kept by hand. A test holds the two halves together: every objective, tag and team an emitted line of the gallery names, and every top-level `custom_data` key an emitted stack carries, has its prefix.

**A write reaches the engine's own state** when it is a `store` clause whose name is the engine's or is not a literal; an `engine` clause; a shipped path the emitter also writes (§2); or a `minecraft:custom_data` key under the engine's prefix on a stack (§7). Each is `DW1150`.

**A write reaches the proof model** when its clause is `space`, `bodies`, `holdings`, `harm` or `any`, whatever its target. Each is `DW1149`, naming the line, the clause, the fact, and that the step which reads or bounds such a write has not landed.

Reading is not judged. A line may read any score, tag, block or body; a read of an objective no line of the build creates is `DW0495`, as for an emitted line. The engine's internal names are not handed by `delvec names` and nothing keeps them; the read of the story a campaign is meant to use is the condition of ADR-0041 step 2.

## 6. An enchantment of the campaign's own **[authored; rows are §12's debt]**

An enchantment's effects are writes, by a second door, and are classed by the same classes in `crates/delvec/data/enchantment-effects-1.21.11.tsv`, complete over three pinned registries **[read: `registries/data.min.json`]** and held to them by the same kind of test as §5.2: `enchantment_effect_component_type` (31 entries), `enchantment_entity_effect_type` (15) and `enchantment_location_based_effect_type` (16), with `attribute` (35) for the `attributes` component. An entry with no row is `any`.

- Effect components entered as `none`, tuning a fight and nothing a proof reads: `ammo_use`, `armor_effectiveness`, `block_experience`, `crossbow_charge_time`, `crossbow_charging_sounds`, `damage`, `item_damage`, `knockback`, `mob_experience`, `projectile_count`, `projectile_piercing`, `projectile_spread`, `repair_with_xp`, `smash_damage_per_fallen_block`, `trident_return_acceleration`, `trident_sound`.
- Effect components that hold entity effects take the join of what they hold: `post_attack`, `post_piercing_attack`, `hit_block`, `tick`, `location_changed`, `projectile_spawned`.
- Entity effects entered as `none`: `play_sound`, `spawn_particles`, `change_item_damage`. `all_of` is the join of its members. `run_function` is a `call`: it names an authored function, and what that function writes is judged in the function.
- `attributes` takes its class from the attribute it changes; entered as `none`: `attack_damage`, `attack_knockback`, `attack_speed`, `sweeping_damage_ratio`, `luck`.
- Everything else is `any` until its row is read, and is refused. Named because the reason is known today: `damage_protection`, `damage_immunity` and the fall and movement attributes change what a body survives and where it gets to, which the reach graph reads (`nav::movement_items`, `DW1043`); `replace_block`, `replace_disk`, `set_block_properties` and `explode` write Space; `summon_entity` writes Bodies; `damage_entity` and `ignite` write Harm; `apply_mob_effect` and `apply_impulse` move a body; `trident_spin_attack_strength` moves its holder.

Beside the effects: `/supported_items`, `/primary_items` and `/exclusive_set` hold ids or tags of the pinned `item` and `enchantment` registries or of the campaign's own tags (`DW1148`).

An authored enchantment is a value of the enchantment registry for this campaign: a stack's `enchantments` (`DW0433`) admits a pinned id or `<ns>:<path>` of a file under `content/enchantment/`.

## 7. A stack carries components **[authored; rows are §12's debt]**

`Stack` gains one field, `components`: a map from a component id to its value in the game's own JSON form. It is one field on the object class, so it reaches every site a stack is written (`for_each_stack`: class kits, loot, `give-item` at every effect root, worn pieces, drops), and the three emitters of a stack (`command_suffix`, `nbt`, `loot_entry`) write it from one deterministic conversion with keys in sorted order.

- A key is a value of the pinned `data_component_type` registry (104 entries **[read]**), with `minecraft:` taken when no namespace is written; any other key is `DW1148`. A key written `!<id>`, which removes a component the item has by default, is classed as a write of that component.
- **A stack reaches what the proofs know a player holds**, so each component has a capability class in `crates/delvec/data/item-components-1.21.11.tsv`, complete over the registry by the same kind of test, with `any` for an entry no row reaches.
- Entered as `none`, changing how a stack looks, sounds, reads or strikes, and nothing a proof reads: `item_model`, `custom_model_data`, `item_name`, `lore`, `rarity`, `tooltip_display`, `tooltip_style`, `enchantment_glint_override`, `dyed_color`, `trim`, `base_color`, `banner_patterns`, `profile`, `break_sound`, `swing_animation`, `unbreakable`, `damage_resistant`, `weapon`, `minimum_attack_charge`, `use_cooldown`, `enchantable`, `repair_cost`, and `custom_data` whose every top-level key is outside the engine's prefix.
- Everything else is `any` and is `DW1149` in this step. Named because the reason is known today: `glider`, `consumable`, `equippable`, `attribute_modifiers`, `death_protection` and `attack_range` change how a body moves, what it survives or what it reaches; `can_place_on`, `can_break` and `tool` let an adventure-mode player write Space; `entity_data`, `bucket_entity_data` and `block_entity_data` carry a body or a block; `container`, `bundle_contents`, `container_loot`, `use_remainder` and `charged_projectiles` hold other stacks; `max_stack_size` changes a count the engine reads (`item-stack-sizes-1.21.11.json`); `lodestone_tracker` and `written_book_content` are the forms of the engine's own compass and journal.
- A key whose fact a typed field of `Stack` already owns (`custom_name`, `enchantments`, `stored_enchantments`, `potion_contents`, `fireworks`) is `DW1152`, naming the field: one fact has one home.
- A stack that carries only `none` components keeps its item id and its count, so every rule that tells stacks apart by id and by the engine's `custom_data` mark reads it as before **[read: `docs/reference/stack-identity.md` §3, a predicate on the bare item matches a stack that carries more]**. The engine's mark and the author's `custom_data` are merged into one compound by the emitter.

A component's value is checked statically for its key, its class and nothing else; whether the game accepts the value is judged in §8.

## 8. What the pinned game judges **[authored, under ADR-0005]**

The static layer stays what ADR-0005 says: no Minecraft process. What it cannot know, the pinned game says at load, and the PackTest ladder already boots the pinned jar over the built tree. The ladder's server is the game's test server and not the dedicated server a delve ships: it loads every resource through the same loaders, with one difference this spec meets, the level it compiles functions at (§5.1). The load check therefore never reports a line above the function level, and is not asked to.

- **The load check.** `validation/packtest-run.sh` reads the server's log through one shared rule (beside `tools/lib/rcon.sh`, bound by `tools/ci/check-live-commands.py` as the other readers of a server's answer are) and fails when the log holds a refusal of any resource of a shipped datapack, authored or emitted: a function dropped, a JSON resource not parsed, a registry that did not load. The exact lines are **[unsupported; U4]** and are established by the round that builds the check, which plants one broken resource of each admitted kind and one broken component, records the line each produces in `docs/reference/authored-content.md`, and keeps the plants as the check's own perturbation test. The check prints the count of shipped resources it bound to, by kind, and a count of zero for a kind the tree ships is red.
- **A stack's components** are asserted where the emitter already asserts a stack on the server: the generated test's item predicate carries each authored component, so a component the game dropped or changed is a red test.
- This layer judges what a campaign's content decides, on a running server, which is the layer the methodology gives it. It adds no check of vanilla behaviour.

## 9. The `run` effect **[authored]**

`run` is a verb of `QuestEffect`: `{ "type": "run", "function": "<path>" }`, where `<path>` is the path of a file under `content/function/` with no extension and no namespace.

- **Where it may appear**: in every effect bundle, at every root `for_each_effect_root` enumerates and at any nesting depth, on the same terms as any verb. It carries the envelope: `when` gates it as it gates every verb.
- **What it may name**: an authored function. A path `content/function/` does not hold is `DW1148`, at the effect's pointer, at `delvec validate`. It cannot name a function tag, an engine function or a function of another namespace: the field holds a path, and the emitter writes the namespace.
- **Who runs it**: with no `audience`, the emitter writes `function <ns>:<path>` and the function runs once in the bundle's own context; the format promises nothing about its executor or its position, and a function called so reads neither. With an `audience` (players or bodies; `run` is admitted by both `Verb::addresses_players` and `Verb::addresses_bodies`), the emitter writes `execute as <selector> at @s run function <ns>:<path>`, once for each one addressed; `in` narrows the audience as it does everywhere. `repeat` is refused (`DW1102`): a function that wants a cadence schedules itself.
- **When it runs**: at its place in the bundle, in the order the document lists the effects, in the same tick, after the lines of the effects before it and before those after it. The engine's own change of state for the event the bundle hangs on is written where it is written today, and `run` moves none of it.
- **What it costs**: the call and everything it calls in the same tick are counted by `DW0984` in the context the bundle runs in; a function that calls itself with no count that bounds it is refused there.
- **What is proven**: the call is emitted at its place, and names a function that ships and that the pinned server loaded. What the function does is the campaign's, and in this step nothing it may write is something a claim reads.

## 10. The codes

| Code | Tier | Refuses | Kind (ADR-0041 §4.8) |
|---|---|---|---|
| `DW1145` | validation | a file under `content/` that cannot ship: not at `content/<kind>/<path>.<ext>`, a kind not admitted, a path or an encoding the copy refuses, a symbolic link, JSON that does not parse | validity |
| `DW1146` | validation | a name that does not resolve (§4) | validity |
| `DW1147` | validation | an authored line the pinned command tree does not parse at the pinned function level: a line no level parses, or one through a node that asks a level above it, either of which makes a delve's server drop the function or, for a macro line, refuse its call | validity |
| `DW1148` | validation | an id in authored content, in `run` or in `components` that no pinned registry holds and the campaign does not ship | validity |
| `DW1149` | validation | an authored write that reaches the proof model: a clause, an enchantment effect, an advancement reward or a stack component whose class is `space`, `bodies`, `holdings`, `harm` or `any` | claim |
| `DW1150` | validation; build for the two arms that need the emitted tree, a store an emitted line names and a path the emitter writes | an authored write to the engine's own state (§5.3) | the engine's own output |
| `DW1151` | validation | an authored command that acts on the server | danger |
| `DW1152` | validation | a `components` key whose fact a typed field of the stack owns | validity |

Each message names the file, line and column or the document pointer, the thing refused, and the repair. `DW1149` and `DW1150` name the row of the table that classed the write, so a wrong row is found by the author it stops.

## 11. The ledger, the gallery, the pages

**The binding** **[authored, under Vacuity]**. `delvec build` prints `content binding: F file(s) of K kind(s) — L line(s) in N function(s), M name(s) resolved (by kind), S store write(s) to the content's own, C call(s); R run effect(s) naming D function(s), U function(s) nothing calls; T stack(s) carrying P component(s); tables: commands a/b clause ends classed, components c/d, enchantment effects e/f`, zeroes included, and writes `validation/content.json` with the same counts, the SHA-256 of each input and a row per file. A function nothing calls is counted and printed, and is not refused.

**The gallery** **[authored, under spec-0039]**. `delvec schema --stage all` exports a stage `content` holding two enumerations, the admitted kinds and the name kinds, so the coverage gate enumerates them as units from the compiler's own export and from nothing else. The gallery primary binds: a file of every admitted kind; every name kind, counted by the ledger; `run` with no audience, with a player audience and with a body audience; a stack with `components` at a kit, a loot and a `give-item` site; an authored enchantment on a stack, with a `post_attack` that plays a sound and calls an authored function that keeps a score of the content's own. Each is accepted by perturbing it and checking an emitted byte moves. A probe's patch may add or replace a file under `content/`, the file's text as its value.

Refusal probes, each the primary plus one declared edit: `a-file-of-no-kind` (`DW1145`), `a-name-that-names-nothing` and `a-point-asked-of-a-box` (`DW1146`), `a-line-the-game-does-not-parse` and `a-line-above-a-functions-level` (`DW1147`), `a-run-of-no-function`, `a-call-to-a-function-it-does-not-hold` and `a-block-the-game-lacks` (`DW1148`), `a-fill-in-a-function`, `an-enchantment-that-lays-blocks` and `a-stack-that-glides` (`DW1149`), `a-score-of-the-engines` and `a-file-the-engine-also-writes` (`DW1150`), `a-function-that-reloads-the-server` (`DW1151`), `a-name-told-twice` (`DW1152`).

**The pages.** `docs/reference/compiler.md` gains the `content/` row of the campaign directory, the copy's place in the pipeline, the `run` row, `components` on the stack row, `validation/content.json` and the binding line; each code has its row on the page of the module that declares it. `docs/reference/authored-content.md` is the creator-facing page: the kinds, the names, what is refused and the repair, and, as its record half, each table row with its read site. `docs/reference/tools.md` gains `delvec names` and the load check. The `/new-delve` page loses its hard rule against writing a function and gains, in its content step, a mandatory move: run `delvec names` before writing a file under `content/`, and take every name from its output. Nothing about content is a question to a person: which kinds, which names and which stores are the agent's.

## 12. What is read, what is unsupported, and who owes it

Read, with the site: the datapack's directories, the registries and their sizes, the tree's permission levels and parsers (§3, §5.1, §6, §7); the pinned function level; that a parse failure drops a whole function (`compiler::commands`, module record); that a bare-item predicate matches a stack carrying more (`stack-identity.md`); and two readings this spec first carried as unsupported, each recorded with its read site in `docs/reference/authored-content.md`:

- **U1** the resource-location grammar: a path takes `a-z`, `0-9`, `_`, `-`, `.` and `/`, a namespace the same without `/`.
- **U3** what the game does with a command above the function level. At parse the node is absent to a source below its level. At load a dedicated server at level 2 drops the whole function; the game's test server, which the PackTest ladder boots, compiles at `owners` and loads it. At run nothing is asked again for a plain line; a macro line is parsed at each call, at the same level, and a refused one stops its function from running.

Unsupported, each owed by a named round before the row or rule it carries is entered as measured:

- **U2** that `{{` occurs in no grammar of the pinned game outside a quoted string. Owed by round 4, by a search of the gallery's whole emitted tree for the two characters and a statement of the SNBT and JSON grammars' first tokens.
- **U4** the log lines a refused resource produces. Owed by round 3, by plant.
- **U5** every class in §5.2, §6 and §7 entered as anything but `any`. The assignment here is made from what each command, effect and component is documented to do; a row is entered as measured only with its read site in the pinned jar or a run on the pinned server, in `docs/reference/authored-content.md`, and a row whose reading disagrees with this spec is entered as read and reported. Owed by rounds 1, 2 and 5.
- **U6** that the game's codecs read a component's numbers from SNBT whatever numeric tag carries them, which is what one conversion from JSON rests on. Owed by round 2, by the gallery's asserted stack.
- **U7** that tags of one id merge across packs. Nothing here rests on it: an authored tag is in the campaign's namespace, and a path the emitter also writes is refused.

## 13. What it changes in ADR-0041, and what it does not prove

- **Corrected in ADR-0041, same branch**: a box inside a selector is the kind `within`, and `box` is six integers (§4). The ADR's examples in §4.2, §4.4 and §5 are rewritten to it.
- **Narrower than ADR-0041 §4.1, as a debt**: the kinds of §3.
- **Not proven, and said so**: what an authored function does; that authored text keeps a hidden way's secret (`DW1060` reads the campaign's strings, and text in a function is not one of them); that a `none` row is right about the game before U5 is paid; that a resource the load check passed behaves as its author meant.
- **A loosening, in those words**: an LLM writes commands that ship. Every line of them passes the walk the emitter's own lines pass, and none writes what a proof or the engine rests on.

## 14. The implementation cut

One feature branch, `feature/free-content`; each round keeps its own branch and enters by a local merge. Rounds 1, 2 and 3 share nothing and run together. Round 4 needs round 1. Rounds 5 and 6 need round 4 and run together. Round 7 is last.

1. **The walk yields a parse.** `parse_line`, the permission read, the selector reading the three consumers need, `integrity` and `chain` moved onto it, the command write table with its completeness test, `compiler::reserved` from the emitted tree. Proof: the gallery's emitted tree and its `chain-length.json` are byte-identical before and after; the agreement test of §5.1; the table test with zero clause ends left to `any`; a planted row that names no path is red.
2. **A stack carries components.** The field at `dsl_version` 0.90.0, the component table and its test, the one conversion and the three emitters, `DW1152`, the `DW1148` and `DW1149` arms for a component, the asserted stack. Proof: the three forms agree on a generated set of values; a perturbed component moves a byte at each site kind; U6.
3. **The load check.** The shared log rule, its binding count, the plants. Proof: each plant reds the ladder and names its resource; an unbroken gallery is green; U3 and U4 recorded.
4. **Content ships.** The loader and the manifest inputs, the path and encoding rules, the kinds `function` and `tags/function`, the names and `delvec names`, the authored arms of `DW1145` to `DW1151` for a function, the `custom_data` arm of `DW1150` on a stack (an authored top-level key under the engine's prefix, which waits here because it reads `compiler::reserved` of round 1 over the field of round 2) with its row on the reference page, the copy and its collision rule, the ledger and the binding line, the one registry entry point with the newly vendored registries. Proof: the listing-order test; the no-`{{` test; each code raised at its line and silent on the repaired file; a `custom_data` key under `dw_` refused at its pointer; U2.
5. **The JSON kinds.** Advancement, predicate, enchantment and the four tag kinds; the enchantment-effect table and its test; an authored enchantment admitted by `enchantments`. Proof: each discriminator and reference arm red and green; the table test; the gallery sword.
6. **The `run` effect.** The verb, its envelope rules, its emission, its `DW1148` arm, its place in `DW0984`. Proof: the emitted line at each root kind and audience; a path nothing holds is refused at its pointer; a self-calling function is `DW0984`.
7. **The gallery and the pages.** The `content` stage of the schema export, the units bound, the fifteen probes, the reference pages, the skill page. Proof: `check-gallery-coverage.py`, `check-dw-codes.py`, `check-diagnostic-messages.py` and `check-skill-page.py` green; the binding line of the gallery in the commit body.

## Acceptance criteria

Checked against `983713ca1`: none holds there, and each is what implementation owes. Each states what it binds to.

1. **The directory.** A campaign with no `content/` builds a tree byte-identical to the one it built before, apart from the binding line and `validation/content.json`, which state zero. Binds to the gallery built with its `content/` removed; one tree.
2. **The copy is ordered and exact.** `crates/delvec/tests/it/content_copy.rs`: the same files handed in two listing orders give byte-identical trees; a function with no name ships byte for byte; a file with a carriage return, a byte-order mark, an upper-case path segment, or at no admitted kind is `DW1145`, and a symbolic link is `DW1145`. Binds to five refusal arms and two builds.
3. **Names.** Each of the five kinds resolves in the gallery and is counted by kind in `validation/content.json`; the gallery's player tree holds no `{{`; each arm of `DW1146` in §4 is raised at its line and column; `delvec names gallery --json` lists every name the gallery's content uses, and `body` names agree with the emitter's own selector for every body the gallery declares. Binds to the gallery's names, their count printed.
4. **One walk.** `validate_line` and the authored check are the same function of `parse_line`; the agreement test of §5.1 runs over the gallery's emitted and authored lines together, the count printed; `integrity` and `chain` read no line's text, and the gallery's `chain-length.json` is unchanged by the move.
5. **The table is held to the tree.** The test of §5.2 prints the clause ends it enumerated from `commands-1.21.11.json` and the number classed by a row, the two equal; a row naming no path is red; deleting any one row turns the lines under it to `DW1149`. The same test stands for the component table over `data_component_type` and the enchantment-effect table over its three registries, with their counts.
6. **The one rule.** For each class of §5.2: a line of it in a gallery function is admitted or is refused with the code the table gives, naming the row. `scoreboard players set #x <own> 1` builds; the same on an objective under `dw.` is `DW1150`; on an objective an emitted line names is `DW1150`; with the objective a macro argument is `DW1150`; `fill` is `DW1149`; `reload` is `DW1151`; `stop` is `DW1147`, and so is the macro line `$op $(name)`, which no server refuses at load. Binds to one line for each of the nine classes a row can state.
7. **The kinds.** Each admitted kind has a file in the gallery; for each, a discriminator outside its registry and a reference to nothing are `DW1148`, an effect or reward classed as a write is `DW1149`, and unparseable JSON is `DW1145`.
8. **`components`.** `delvec schema --stage classes` and `--stage quests` export `components` on a stack at `dsl_version` 0.90.0; a component of class `none` is emitted identically in meaning by the three stack emitters and is asserted on the server; an unknown key is `DW1148`, `glider` is `DW1149`, `custom_name` in `components` is `DW1152`, a `custom_data` key under `dw_` is `DW1150`.
9. **`run`.** The schema exports the verb; at every effect root kind the gallery's bundle holds the line §9 states, for no audience, a player audience and a body audience; a path nothing holds is `DW1148` at the effect's pointer; `repeat` on it is `DW1102`; a function that calls itself is `DW0984`.
10. **The pinned game.** The load check fails on each plant of §8, naming the resource, and passes the gallery, printing the resources it bound to by kind, none zero for a kind the gallery ships; the mecha cross-check's count of functions includes the authored ones.
11. **The gallery and the pages.** The units of the `content` stage, `run` and `components` are bound in the gallery primary; the fifteen probes of §11 are refused with their codes; `docs/reference/compiler.md`, `docs/reference/authored-content.md`, `docs/reference/tools.md` and the `/new-delve` page state what §11 lists; `check-dw-codes.py`, `check-diagnostic-messages.py`, `check-gallery-coverage.py` and `check-skill-page.py` are green.
12. **The debts are paid or stand named.** `docs/reference/authored-content.md` holds, for U1 to U6, the read site or the run that settled each, and for every table row entered as anything but `any`, its read site; a row with none is `any` in the shipped table.

## Measurements this spec states

Written into the commit bodies that land the implementation: the gallery's `content binding` line; the three tables' counts; the agreement test's line count; the load check's binding by kind; the clause-end count of `commands-1.21.11.json` re-measured by the test.
