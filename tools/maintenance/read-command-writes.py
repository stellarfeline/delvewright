#!/usr/bin/env python3
"""Read every row of `crates/delvec/data/command-writes-1.21.11.tsv` against the
PINNED server jar, and write the record of each reading into
`docs/reference/authored-content.md` (spec-0144 §12, U5 for the command table).

The table gives every clause of the pinned command tree a write class. A row is
entered as measured only with its read site in the pinned jar, so this tool
states, for every row, the command class that registers the row's root, the
handler method(s) the row reaches, and the call(s) in their bytecode that make
the class what it is: `BlockInput.place` makes `setblock` a write of Space,
`ScoreAccess.set` makes `scoreboard players set` a write of a store, and a
handler whose only effect is a packet or a reply makes its row `none`.

What it proves, per row:

- the root's literal is a string constant of the registering class's `register`
  (so the class is the one the command tree's root came from);
- every call the evidence names is invoked by one of the handler methods named;
- for a row of class `none`, no handler named calls any of `WRITES`, the calls
  that change the world, a body, a holding, a store, a rule or the server that
  the other rows cite.

A row of the table no evidence entry reaches, an evidence entry no row uses, or
a reading that fails is an error and exits non-zero. Nothing is written then.

    tools/maintenance/read-command-writes.py            # read, and write the record
    tools/maintenance/read-command-writes.py --check    # non-zero if the record would change

The jar is identified by `versions.toml` and refused unless its sha256 matches
the pin; the mappings come from piston-meta and are refused unless their sha1 is
`MAPPINGS_SHA1`. No obfuscated name is written down here or in the record.

Requires a JDK >= 21 (`JAVA_HOME`, else `javap` on PATH) and network access. A
maintenance tool: CI reads the committed table and never runs this. Run it when
the MC pin moves or a row of the table changes.
"""

from __future__ import annotations

import argparse
import functools
import hashlib
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import urllib.request
import zipfile

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "lib"))
from versions import PinError, pin as versions_pin  # noqa: E402

ROOT = pathlib.Path(__file__).resolve().parents[2]
TABLE = ROOT / "crates/delvec/data/command-writes-1.21.11.tsv"
RECORD = ROOT / "docs/reference/authored-content.md"
BEGIN = "<!-- read-command-writes: begin -->"
END = "<!-- read-command-writes: end -->"
MANIFEST = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json"
MAPPINGS_SHA1 = "5621e9253f05fd57872bbe7f8ddf5f9a7d525955"
CMD = "net.minecraft.server.commands."

# The calls the rows cite as writes. A `none` row's handlers call none of them.
WRITES = {
    "BlockInput.place", "Level.setBlock", "LevelWriter.setBlock", "StructureTemplate.placeInWorld",
    "ConfiguredFeature.place", "JigsawPlacement.generateJigsaw", "ChunkAccess.fillBiomesFromNoise",
    "BlockEntity.loadWithComponents", "Entity.teleportTo", "Entity.forceSetRotation",
    "Entity.startRiding", "Entity.stopRiding", "LivingEntity.addEffect", "LivingEntity.removeEffect",
    "LivingEntity.removeAllEffects", "ServerPlayer.setCamera", "AttributeInstance.setBaseValue",
    "AttributeInstance.addPermanentModifier", "AttributeInstance.removeModifier", "Entity.load",
    "EntityType.loadEntityRecursive", "SummonCommand.createEntity", "Inventory.add",
    "Inventory.clearOrCountMatchingItems", "SlotAccess.set", "Container.setItem", "ItemStack.enchant",
    "ServerPlayer.awardRecipes", "ServerPlayer.resetRecipes", "ServerPlayer.setExperiencePoints",
    "ServerPlayer.setExperienceLevels", "Entity.hurtServer", "Entity.kill", "ScoreAccess.set",
    "ScoreAccess.add", "ScoreAccess.unlock", "ScoreAccess.display", "Scoreboard.addObjective",
    "Scoreboard.removeObjective", "Scoreboard.resetSinglePlayerScore",
    "Scoreboard.resetAllPlayerScores", "Scoreboard.setDisplayObjective", "Scoreboard.addPlayerTeam",
    "Scoreboard.addPlayerToTeam", "Objective.setDisplayName", "Entity.addTag", "Entity.removeTag",
    "CustomBossEvents.create", "CustomBossEvents.remove", "CustomBossEvent.setValue",
    "CommandStorage.set", "DataAccessor.setData", "PlayerAdvancements.award",
    "PlayerAdvancements.revoke", "Stopwatches.add", "Stopwatches.remove", "Stopwatches.update",
    "GameRules.set", "MinecraftServer.setDifficulty", "MinecraftServer.setDefaultGameType",
    "ServerPlayer.setGameMode", "ServerLevel.setDayTime", "ServerLevel.setWeatherParameters",
    "WorldBorder.setSize", "ServerLevel.setChunkForced", "ServerLevel.setRespawnData",
    "ServerPlayer.setRespawnPosition", "ServerPlayer.openDialog", "ServerWaypointManager.trackWaypoint",
    "RandomSequences.reset", "ServerLevel.getRandomSequence", "TimerQueue.schedule",
    "TimerQueue.remove", "MinecraftServer.reloadResources", "ReloadCommand.reloadPacks",
}

# (row pattern, class, handler methods or "*" for every method, calls the
# handlers invoke[, write calls the handler holds on a branch another row
# classes]). A pattern is the row's path; a `*` segment stands for any one node.
# The registering class is the class of the root's first entry unless
# `REGISTERS` names it. The fifth element is a reading by hand of the handler's
# branches, and the record says so on the row.
EVIDENCE: list[tuple] = [
    # --- none: what is shown, said, heard or drawn; a query; control flow
    ("help", "HelpCommand", "*", ("CommandSourceStack.sendSuccess",)),
    ("list", "ListPlayersCommand", "*", ("CommandSourceStack.sendSuccess",)),
    ("locate", "LocateCommand", "*", ("CommandSourceStack.sendSuccess",)),
    ("me", "EmoteCommands", "*", ("ChatType.bind",)),
    ("msg", "MsgCommand", "sendMessage", ("ServerPlayer.sendChatMessage",)),
    ("tell", "MsgCommand", "*", ("LiteralArgumentBuilder.redirect",)),
    ("w", "MsgCommand", "*", ("LiteralArgumentBuilder.redirect",)),
    ("say", "SayCommand", "*", ("ChatType.bind",)),
    ("teammsg", "TeamMsgCommand", "sendMessage", ("ServerPlayer.sendChatMessage",)),
    ("tm", "TeamMsgCommand", "*", ("LiteralArgumentBuilder.redirect",)),
    ("tellraw", "TellRawCommand", "*", ("ServerPlayer.sendSystemMessage",)),
    ("title", "TitleCommand", "*", ("ServerCommonPacketListenerImpl.send",)),
    ("particle", "ParticleCommand", "sendParticles", ("ServerLevel.sendParticles",)),
    ("playsound", "PlaySoundCommand", "playSound", ('ClientboundSoundPacket."<init>"',)),
    ("stopsound", "StopSoundCommand", "stopSound", ("ServerCommonPacketListenerImpl.send",)),
    ("seed", "SeedCommand", "*", ("ServerLevel.getSeed",)),
    ("version", "VersionCommand", "*", ("WorldVersion.id",)),
    ("xp", "ExperienceCommand", "register", ("LiteralArgumentBuilder.redirect",)),
    ("experience query", "ExperienceCommand", "queryExperience", ()),
    ("datapack list", "DataPackCommand", "listEnabledPacks,listAvailablePacks", ("PackRepository.getSelectedPacks",)),
    ("team list", "TeamCommand", "listTeams,listMembers", ("Scoreboard.getPlayerTeams",)),
    ("waypoint list", "WaypointCommand", "listWaypoints", ("ServerWaypointManager.transmitters",)),
    ("worldborder get", "WorldBorderCommand", "getSize", ("WorldBorder.getSize",)),
    ("forceload query", "ForceLoadCommand", "queryForceLoad,listForceLoad", ("ServerLevel.getForceLoadedChunks",)),
    ("gamerule", "GameRuleCommand", "queryRule", ("GameRules.get",)),
    ("difficulty", "DifficultyCommand", "lambda$register$3", ("LevelAccessor.getDifficulty",)),
    ("time query", "TimeCommand", "getDayTime", ("Level.getDayTime",)),
    ("random value", "RandomCommand", "randomSample", ("Level.getRandom",), ("ServerLevel.getRandomSequence",)),
    ("random roll", "RandomCommand", "randomSample", ("Level.getRandom",), ("ServerLevel.getRandomSequence",)),
    ("attribute target attribute get", "AttributeCommand", "getAttributeValue", ("LivingEntity.getAttributeValue",)),
    ("attribute target attribute base get", "AttributeCommand", "getAttributeBase", ("LivingEntity.getAttributeBaseValue",)),
    ("attribute target attribute modifier value get", "AttributeCommand", "getAttributeModifier", ("LivingEntity.getAttributes",)),
    ("data get", "DataCommands", "getData", ("DataAccessor.getData",)),
    ("tag targets list", "TagCommand", "listTags", ("Entity.getTags",)),
    ("scoreboard objectives list", "ScoreboardCommand", "listObjectives", ("Scoreboard.getObjectives",)),
    ("scoreboard players list", "ScoreboardCommand", "listTrackedPlayers,listTrackedPlayerScores", ("Scoreboard.getTrackedPlayers",)),
    ("scoreboard players get", "ScoreboardCommand", "getScore", ("Scoreboard.getPlayerScoreInfo",)),
    ("bossbar list", "BossBarCommands", "listBars", ("CustomBossEvents.getEvents",)),
    ("bossbar get", "BossBarCommands", "getValue,getMax,getVisible,getPlayers", ("CustomBossEvent.getValue",)),
    ("stopwatch query", "StopwatchCommand", "queryStopwatch", ("Stopwatch.elapsedSeconds",)),
    ("return", "ReturnCommand", "*", ('ReturnCommand$ReturnValueCustomExecutor."<init>"',)),
    ("execute align", "ExecuteCommand", "lambda$register$12", ("CommandSourceStack.withPosition",)),
    ("execute anchored", "ExecuteCommand", "lambda$register$13", ("CommandSourceStack.withAnchor",)),
    ("execute as", "ExecuteCommand", "lambda$register$3", ("CommandSourceStack.withEntity",)),
    ("execute at", "ExecuteCommand", "lambda$register$4", ("CommandSourceStack.withLevel", "CommandSourceStack.withPosition", "CommandSourceStack.withRotation")),
    ("execute facing", "ExecuteCommand", "lambda$register$10,lambda$register$11", ("CommandSourceStack.facing",)),
    ("execute in", "ExecuteCommand", "lambda$register$14", ("CommandSourceStack.withLevel",)),
    ("execute on", "ExecuteCommand", "createRelationOperations", ("LiteralArgumentBuilder.fork",)),
    ("execute positioned", "ExecuteCommand", "lambda$register$5,lambda$register$6,lambda$register$7", ("CommandSourceStack.withPosition",)),
    ("execute rotated", "ExecuteCommand", "lambda$register$8,lambda$register$9", ("CommandSourceStack.withRotation",)),
    ("execute * biome", "ExecuteCommand", "lambda$addConditionals$36", ("LevelReader.getBiome",)),
    ("execute * block", "ExecuteCommand", "lambda$addConditionals$35", ('BlockInWorld."<init>"',)),
    ("execute * blocks", "ExecuteCommand", "checkRegions", ("BoundingBox.fromCorners",)),
    ("execute * data", "ExecuteCommand", "checkMatchingData", ("NbtPathArgument$NbtPath.countMatching",)),
    ("execute * dimension", "ExecuteCommand", "lambda$addConditionals$38", ("DimensionArgument.getDimension",)),
    ("execute * entity", "ExecuteCommand", "lambda$addConditionals$50,lambda$addConditionals$51", ("EntityArgument.getOptionalEntities",)),
    ("execute * items", "ExecuteCommand", "countItems", ("SlotAccess.get",)),
    ("execute * loaded", "ExecuteCommand", "isChunkLoaded", ("ServerLevel.areEntitiesLoaded",)),
    ("execute * predicate", "ExecuteCommand", "checkCustomPredicate", ("LootContext$Builder.create",)),
    ("execute * score", "ExecuteCommand", "checkScore", ("Scoreboard.getPlayerScoreInfo",)),
    ("execute * stopwatch", "ExecuteCommand", "checkStopwatch", ("Stopwatch.elapsedSeconds",)),
    # --- call
    ("execute * function", "ExecuteCommand", "*", ('CallFunction."<init>"',)),
    ("execute run", "ExecuteCommand", "register", ("CommandDispatcher.getRoot",)),
    ("function", "FunctionCommand", "*", ('CallFunction."<init>"',)),
    ("schedule function", "ScheduleCommand", "*", ("TimerQueue.schedule",)),
    ("schedule clear", "ScheduleCommand", "remove", ("TimerQueue.remove",)),
    ("return run", "ReturnCommand", "*", ('ReturnCommand$ReturnFromCommandCustomModifier."<init>"',)),
    # --- store
    ("data * storage", "StorageDataAccessor", "setData", ("CommandStorage.set",)),
    ("tag targets add", "TagCommand", "addTag", ("Entity.addTag",)),
    ("tag targets remove", "TagCommand", "removeTag", ("Entity.removeTag",)),
    ("scoreboard objectives add", "ScoreboardCommand", "addObjective", ("Scoreboard.addObjective",)),
    ("scoreboard objectives remove", "ScoreboardCommand", "removeObjective", ("Scoreboard.removeObjective",)),
    ("scoreboard objectives modify", "ScoreboardCommand", "setDisplayName,setRenderType,setDisplayAutoUpdate,setObjectiveFormat", ("Objective.setDisplayName", "Objective.setRenderType")),
    ("scoreboard players set", "ScoreboardCommand", "setScore", ("Scoreboard.getOrCreatePlayerScore", "ScoreAccess.set")),
    ("scoreboard players add", "ScoreboardCommand", "addScore", ("ScoreAccess.set",)),
    ("scoreboard players remove", "ScoreboardCommand", "removeScore", ("ScoreAccess.set",)),
    ("scoreboard players enable", "ScoreboardCommand", "enableTrigger", ("ScoreAccess.unlock",)),
    ("scoreboard players display", "ScoreboardCommand", "setScoreDisplay,setScoreNumberFormat", ("ScoreAccess.display", "ScoreAccess.numberFormatOverride")),
    ("scoreboard players operation", "ScoreboardCommand", "performOperation", ("Scoreboard.getOrCreatePlayerScore", "OperationArgument$Operation.apply")),
    ("scoreboard players reset targets objective", "ScoreboardCommand", "resetScore", ("Scoreboard.resetSinglePlayerScore",)),
    ("bossbar add", "BossBarCommands", "createBar", ("CustomBossEvents.create",)),
    ("bossbar remove", "BossBarCommands", "removeBar", ("CustomBossEvents.remove",)),
    ("bossbar set", "BossBarCommands", "setValue,setMax,setColor,setStyle,setName,setPlayers,setVisible", ("CustomBossEvent.setValue",)),
    ("advancement grant targets *", "AdvancementCommands$Action$1", "*", ("PlayerAdvancements.award",)),
    ("advancement revoke targets *", "AdvancementCommands$Action$2", "*", ("PlayerAdvancements.revoke",)),
    ("stopwatch create", "StopwatchCommand", "createStopwatch", ("Stopwatches.add",)),
    ("stopwatch remove", "StopwatchCommand", "removeStopwatch", ("Stopwatches.remove",)),
    ("stopwatch restart", "StopwatchCommand", "restartStopwatch", ("Stopwatches.update",)),
    ("trigger", "TriggerCommand", "addValue,setValue,simpleTrigger", ("ScoreAccess.add", "ScoreAccess.set")),
    ("execute store * score", "ExecuteCommand", "*", ("Scoreboard.getOrCreatePlayerScore", "ScoreAccess.set")),
    ("execute store * bossbar", "ExecuteCommand", "*", ("CustomBossEvent.setValue", "CustomBossEvent.setMax")),
    ("execute store * storage", "StorageDataAccessor", "setData", ("CommandStorage.set",)),
    # --- space
    ("setblock", "SetBlockCommand", "setBlock", ("BlockInput.place",)),
    ("fill", "FillCommand", "fillBlocks", ("BlockInput.place",)),
    ("clone", "CloneCommands", "clone", ("Level.setBlock",)),
    ("place", "PlaceCommand", "placeTemplate,placeFeature,placeJigsaw,placeStructure", ("StructureTemplate.placeInWorld", "ConfiguredFeature.place", "JigsawPlacement.generateJigsaw")),
    ("fillbiome", "FillBiomeCommand", "*", ("ChunkAccess.fillBiomesFromNoise",)),
    ("data * block", "BlockDataAccessor", "setData", ("BlockEntity.loadWithComponents",)),
    ("execute store * block", "BlockDataAccessor", "setData", ("BlockEntity.loadWithComponents",)),
    # --- bodies
    ("summon", "SummonCommand", "createEntity", ("EntityType.loadEntityRecursive",)),
    ("teleport", "TeleportCommand", "performTeleport", ("Entity.teleportTo",)),
    ("tp", "TeleportCommand", "performTeleport", ("Entity.teleportTo",)),
    ("rotate", "RotateCommand", "rotate", ("Entity.forceSetRotation",)),
    ("ride", "RideCommand", "mount,dismount", ("Entity.startRiding", "Entity.stopRiding")),
    ("spreadplayers", "SpreadPlayersCommand", "setPlayerPositions", ("Entity.teleportTo",)),
    ("effect", "EffectCommands", "giveEffect,clearEffect,clearEffects", ("LivingEntity.addEffect", "LivingEntity.removeEffect")),
    ("spectate", "SpectateCommand", "spectate", ("ServerPlayer.setCamera",)),
    ("attribute", "AttributeCommand", "setAttributeBase,addModifier,removeModifier", ("AttributeInstance.setBaseValue", "AttributeInstance.addPermanentModifier", "AttributeInstance.removeModifier")),
    ("data * entity", "EntityDataAccessor", "setData", ("Entity.load",)),
    ("execute summon", "ExecuteCommand", "spawnEntityAndRedirect", ("SummonCommand.createEntity",)),
    ("execute store * entity", "EntityDataAccessor", "setData", ("Entity.load",)),
    # --- holdings
    ("give", "GiveCommand", "giveItem", ("Inventory.add",)),
    ("clear", "ClearInventoryCommands", "clearInventory", ("Inventory.clearOrCountMatchingItems",)),
    ("item", "ItemCommands", "setEntityItem,setBlockItem", ("SlotAccess.set", "Container.setItem")),
    ("loot", "LootCommand", "playerGive,setSlots,blockReplace", ("Inventory.add", "SlotAccess.set", "Container.setItem")),
    ("enchant", "EnchantCommand", "enchant", ("ItemStack.enchant",)),
    ("recipe", "RecipeCommand", "giveRecipes,takeRecipes", ("ServerPlayer.awardRecipes", "ServerPlayer.resetRecipes")),
    ("experience", "ExperienceCommand$Type", "*", ("ServerPlayer.setExperiencePoints", "ServerPlayer.setExperienceLevels")),
    # --- harm
    ("damage", "DamageCommand", "damage", ("Entity.hurtServer",)),
    ("kill", "KillCommand", "kill", ("Entity.kill",)),
    # --- engine
    ("defaultgamemode", "DefaultGameModeCommands", "setMode", ("MinecraftServer.setDefaultGameType",)),
    ("gamemode", "GameModeCommand", "setGameMode", ("ServerPlayer.setGameMode",)),
    ("setworldspawn", "SetWorldSpawnCommand", "setSpawn", ("ServerLevel.setRespawnData",)),
    ("spawnpoint", "SetSpawnCommand", "setSpawn", ("ServerPlayer.setRespawnPosition",)),
    ("weather", "WeatherCommand", "setClear,setRain,setThunder", ("ServerLevel.setWeatherParameters",)),
    ("dialog", "DialogCommand", "showDialog", ("ServerPlayer.openDialog",)),
    ("team", "TeamCommand", "createTeam,joinTeam", ("Scoreboard.addPlayerTeam", "Scoreboard.addPlayerToTeam")),
    ("waypoint", "WaypointCommand", "mutateIcon", ("ServerWaypointManager.trackWaypoint",)),
    ("worldborder", "WorldBorderCommand", "setSize,setCenter", ("WorldBorder.setSize", "WorldBorder.setCenter")),
    ("forceload", "ForceLoadCommand", "changeForceLoad", ("ServerLevel.setChunkForced",)),
    ("gamerule * value", "GameRuleCommand", "setRule", ("GameRules.set",)),
    ("difficulty *", "DifficultyCommand", "setDifficulty", ("MinecraftServer.setDifficulty",)),
    ("time set", "TimeCommand", "setTime", ("ServerLevel.setDayTime",)),
    ("time add", "TimeCommand", "addTime", ("ServerLevel.setDayTime",)),
    ("random * range sequence", "RandomCommand", "randomSample", ("ServerLevel.getRandomSequence",)),
    ("random reset", "RandomCommand", "resetSequence,resetAllSequences", ("RandomSequences.reset", "RandomSequences.clear")),
    ("scoreboard objectives setdisplay", "ScoreboardCommand", "setDisplaySlot,clearDisplaySlot", ("Scoreboard.setDisplayObjective",)),
    ("scoreboard players reset", "ScoreboardCommand", "resetScores", ("Scoreboard.resetAllPlayerScores",)),
    ("advancement grant targets everything", "AdvancementCommands$Action$1", "*", ("PlayerAdvancements.award",)),
    ("advancement revoke targets everything", "AdvancementCommands$Action$2", "*", ("PlayerAdvancements.revoke",)),
    # --- server
    ("datapack", "DataPackCommand", "enablePack,disablePack", ("ReloadCommand.reloadPacks",)),
    ("reload", "ReloadCommand", "reloadPacks", ("MinecraftServer.reloadResources",)),
    ("test", "net.minecraft.gametest.framework.TestCommand", "*", ()),
    ("fetchprofile", "FetchProfileCommand", "resolveName,resolveId", ("Services.profileResolver",)),
    ("ban", "BanPlayerCommands", "banPlayers", ('UserBanListEntry."<init>"',)),
    ("ban-ip", "BanIpCommands", "banIp", ('IpBanListEntry."<init>"',)),
    ("banlist", "BanListCommands", "*", ()),
    ("debug", "DebugCommand", "start", ("MinecraftServer.startTimeProfiler",)),
    ("deop", "DeOpCommands", "deopPlayers", ("MinecraftServer.kickUnlistedPlayers",)),
    ("jfr", "JfrCommand", "startJfr", ("JvmProfiler.start",)),
    ("kick", "KickCommand", "kickPlayers", ("ServerCommonPacketListenerImpl.disconnect",)),
    ("op", "OpCommand", "opPlayers", ("MinecraftServer.getPlayerList",)),
    ("pardon", "PardonCommand", "pardonPlayers", ("MinecraftServer.getPlayerList",)),
    ("pardon-ip", "PardonIpCommand", "unban", ("MinecraftServer.getPlayerList",)),
    ("perf", "PerfCommand", "startProfilingDedicatedServer", ("MinecraftServer.startRecordingMetrics",)),
    ("publish", "PublishCommand", "publish", ("MinecraftServer.publishServer",)),
    ("save-all", "SaveAllCommand", "saveAll", ("MinecraftServer.saveEverything",)),
    ("save-off", "SaveOffCommand", "*", ()),
    ("save-on", "SaveOnCommand", "*", ()),
    ("setidletimeout", "SetPlayerIdleTimeoutCommand", "setIdleTimeout", ("MinecraftServer.setPlayerIdleTimeout",)),
    ("stop", "StopCommand", "*", ("MinecraftServer.halt",)),
    ("tick", "TickCommand", "setTickingRate,setFreeze", ("ServerTickRateManager.setTickRate",)),
    ("transfer", "TransferCommand", "transfer", ('ClientboundTransferPacket."<init>"',)),
    ("whitelist", "WhitelistCommand", "addPlayers,enableWhitelist", ('UserWhiteListEntry."<init>"', "MinecraftServer.setUsingWhitelist")),
]

# The class that registers a root, where it is not the class of the root's first
# evidence entry (whose handler lives in a helper class).
REGISTERS = {
    "advancement": "AdvancementCommands",
    "data": "DataCommands",
    "experience": "ExperienceCommand",
}

PRIM = {"void": "V", "boolean": "Z", "byte": "B", "char": "C", "short": "S", "int": "I", "long": "J", "float": "F", "double": "D"}


def fail(msg: str) -> None:
    sys.exit(f"read-command-writes: {msg}")


def javap_bin() -> str:
    home = os.environ.get("JAVA_HOME")
    if home:
        return str(pathlib.Path(home) / "bin" / "javap")
    found = shutil.which("javap")
    if not found:
        fail("no `javap` on PATH and no JAVA_HOME")
    return found


def fetch(url: str, dest: pathlib.Path, algo: str, want: str) -> None:
    if not dest.exists():
        sys.stderr.write(f"  fetching {url}\n")
        with urllib.request.urlopen(url) as r, open(dest, "wb") as f:
            shutil.copyfileobj(r, f)
    got = hashlib.new(algo, dest.read_bytes()).hexdigest()
    if got != want:
        fail(f"{dest.name}: {algo} is {got}, the pin says {want} — refusing")


class Jar:
    """The pinned server's classes, read through javap and named through the
    published mappings."""

    def __init__(self, jar: pathlib.Path, mappings: pathlib.Path):
        self.jar = str(jar)
        self.javap = javap_bin()
        self.d2o: dict[str, str] = {}
        self.o2d: dict[str, str] = {}
        raw: list[tuple[str, str, str, str, str]] = []
        cur = None
        for line in mappings.read_text(encoding="utf8").splitlines():
            if line.startswith("#"):
                continue
            if not line.startswith((" ", "\t")):
                m = re.match(r"^(\S+) -> (\S+):$", line)
                cur = None
                if m:
                    self.d2o[m.group(1)] = m.group(2)
                    self.o2d[m.group(2)] = m.group(1)
                    cur = m.group(1)
                continue
            m = re.match(r"^(?:\d+:\d+:)?(\S+) (\S+?)\(([^)]*)\) -> (\S+)$", line.strip())
            if m and cur:
                raw.append((cur, m.group(1), m.group(2), m.group(3), m.group(4)))
        self.meth: dict[tuple[str, str, str], str] = {}
        for cls, ret, name, args, obf in raw:
            desc = "(" + "".join(self._desc(a) for a in args.split(",") if a) + ")" + self._desc(ret)
            self.meth[(self.d2o[cls], obf, desc)] = name
        self.code: dict[str, str] = {}

    def _desc(self, t: str, obf: bool = False) -> str:
        dim = t.count("[]")
        base = re.sub(r"<.*>", "", t.replace("[]", "").strip())
        s = PRIM.get(base) or "L" + (base if obf else self.d2o.get(base, base)).replace(".", "/") + ";"
        return "[" * dim + s

    def disassemble(self, obf: str) -> str:
        if obf not in self.code:
            p = subprocess.run([self.javap, "-p", "-c", "-constants", "-classpath", self.jar, obf],
                               capture_output=True, text=True)
            if p.returncode != 0:
                fail(f"javap refused {obf}: {p.stderr.strip()}")
            self.code[obf] = p.stdout
        return self.code[obf]

    @functools.lru_cache(None)
    def supers(self, obf: str) -> tuple[str, ...]:
        if obf not in self.o2d:
            return ()
        head = self.disassemble(obf).split("{", 1)[0]
        out: list[str] = []
        for kw in ("extends", "implements"):
            m = re.search(rf"\b{kw} ([\w.$<>, ]+?)(?: implements| extends|$)", head.strip())
            if m:
                text = m.group(1)
                while "<" in text:
                    text = re.sub(r"<[^<>]*>", "", text)
                out += [x.strip() for x in text.split(",") if x.strip()]
        return tuple(out)

    def resolve(self, owner: str, name: str, desc: str, depth: int = 0) -> str | None:
        if (owner, name, desc) in self.meth:
            return self.o2d.get(owner, owner).split(".")[-1] + "." + self.meth[(owner, name, desc)]
        if depth < 10:
            for s in self.supers(owner):
                r = self.resolve(s, name, desc, depth + 1)
                if r:
                    return r
        if depth == 0:
            return self.o2d.get(owner, owner).split(".")[-1] + "." + name
        return None

    def methods(self, cls: str) -> dict[str, tuple[list[str], list[str]]]:
        """{method: (calls, string constants)} of `cls`, by Mojang name."""
        if cls not in self.d2o:
            fail(f"the mappings have no class {cls} — the pin moved under this tool")
        obf = self.d2o[cls]
        out: dict[str, tuple[list[str], list[str]]] = {}
        cur = None
        for line in self.disassemble(obf).splitlines():
            if line.startswith("  ") and not line.startswith("    ") and "(" in line:
                m = re.match(r"^  (?:.*? )?([\w$<>]+)\(([^)]*)\)(?: throws [^;{]*)?;?$", line.rstrip())
                if m:
                    head = line.strip()
                    rm = re.match(r"^(?:(?:public|private|protected|static|final|synchronized|abstract|native|default)\s+)*(?:<.*?>\s+)?(\S+)\s+[\w$<>]+\(", head)
                    ret = rm.group(1) if rm and m.group(1) not in ("<init>", "<clinit>") else "void"
                    args = m.group(2)
                    while "<" in args:
                        args = re.sub(r"<[^<>]*>", "", args)
                    desc = "(" + "".join(self._desc(a, obf=True) for a in args.split(",") if a.strip()) + ")" + self._desc(ret, obf=True)
                    cur = self.meth.get((obf, m.group(1), desc), m.group(1))
                    out.setdefault(cur, ([], []))
                    continue
            if cur is None:
                continue
            mm = re.search(r"// (?:Interface)?Method ([\w/$]+)\.([\w$<>\"]+):(\S+)", line)
            if mm:
                r = self.resolve(mm.group(1).replace("/", "."), mm.group(2), mm.group(3))
                if r:
                    out[cur][0].append(r)
            ms = re.search(r"// String (.*)$", line)
            if ms:
                out[cur][1].append(ms.group(1))
        return out


def full(cls: str) -> str:
    if "." in cls:
        return cls
    if cls.split("$")[0] in ("DataCommands", "BlockDataAccessor", "EntityDataAccessor", "StorageDataAccessor"):
        return CMD + "data." + cls
    return CMD + cls


def matches(pattern: str, path: list[str]) -> bool:
    p = pattern.split(" ")
    return len(p) == len(path) and all(a == "*" or a == b for a, b in zip(p, path))


def read_table() -> list[tuple[list[str], str]]:
    rows = []
    for line in TABLE.read_text(encoding="utf8").splitlines():
        if not line or line.startswith("#"):
            continue
        cols = line.split("\t")
        rows.append((cols[0].split(" "), cols[1]))
    return rows


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--check", action="store_true", help="non-zero if the record would change")
    ap.add_argument("--work", help="cache directory for the jar and the mappings")
    args = ap.parse_args()
    work = pathlib.Path(args.work or (pathlib.Path.home() / ".cache/delvewright/read-command-writes"))
    work.mkdir(parents=True, exist_ok=True)
    try:
        version = versions_pin("minecraft", "version")
        url = versions_pin("minecraft", "server_jar_url")
        sha = versions_pin("minecraft", "server_jar_sha256")
    except PinError as e:
        fail(str(e))
    outer = work / f"server-{version}.jar"
    fetch(url, outer, "sha256", sha)
    with urllib.request.urlopen(MANIFEST) as r:
        manifest = json.load(r)
    entry = next((v for v in manifest["versions"] if v["id"] == version), None)
    if entry is None:
        fail(f"piston-meta lists no version {version}")
    with urllib.request.urlopen(entry["url"]) as r:
        vjson = json.load(r)
    mappings = work / f"server-{version}.txt"
    fetch(vjson["downloads"]["server_mappings"]["url"], mappings, "sha1", MAPPINGS_SHA1)
    inner = work / f"server-{version}-inner.jar"
    if not inner.exists():
        with zipfile.ZipFile(outer) as z:
            inner.write_bytes(z.read(f"META-INF/versions/{version}/server-{version}.jar"))
    jar = Jar(inner, mappings)

    rows = read_table()
    used: set[int] = set()
    errors: list[str] = []
    record: list[tuple[str, str, str, str, str]] = []
    registered: dict[str, str] = {}
    for path, klass in rows:
        hits = [k for k, e in enumerate(EVIDENCE) if matches(e[0], path)]
        if not hits:
            errors.append(f"row `{' '.join(path)}` ({klass}): no evidence entry reaches it")
            continue
        k = max(hits, key=lambda i: sum(s != "*" for s in EVIDENCE[i][0].split(" ")))
        used.add(k)
        _, cls, methods, needs = EVIDENCE[k][:4]
        sibling = set(EVIDENCE[k][4]) if len(EVIDENCE[k]) > 4 else set()
        ms = jar.methods(full(cls))
        chosen = ms if methods == "*" else {m: ms[m] for m in methods.split(",") if m in ms}
        if methods != "*":
            missing = [m for m in methods.split(",") if m not in ms]
            if missing:
                errors.append(f"row `{' '.join(path)}`: {cls} has no method {', '.join(missing)}")
                continue
        calls = {c for v in chosen.values() for c in v[0]}
        absent = [n for n in needs if n not in calls]
        if absent:
            errors.append(f"row `{' '.join(path)}`: {cls}.{methods} calls none of {', '.join(absent)}")
            continue
        if klass == "none":
            writes = sorted((calls & WRITES) - sibling)
            if writes:
                errors.append(f"row `{' '.join(path)}` is `none` and {cls}.{methods} calls {', '.join(writes)}")
                continue
        root = path[0]
        if root not in registered:
            reg = REGISTERS.get(root) or next(e[1] for e in EVIDENCE if e[0].split(" ")[0] == root)
            if root not in jar.methods(full(reg)).get("register", ([], []))[1]:
                errors.append(f"root `{root}`: {reg.split('.')[-1]}.register holds no string `{root}`")
                continue
            registered[root] = reg.split(".")[-1]
        site = f"`{cls.split('.')[-1]}.{methods}`" if methods != "*" else f"`{cls.split('.')[-1]}` (every method)"
        why = ", ".join(f"`{n}`" for n in needs) if needs else "registration only (a command above a function's level)"
        if sibling:
            why += "; " + ", ".join(f"`{n}`" for n in sorted(sibling)) + " only on the branch another row classes (read by hand)"
        record.append((" ".join(path), klass, registered[root], site, why))
    for k, e in enumerate(EVIDENCE):
        if k not in used:
            errors.append(f"evidence `{e[0]}` reaches no row of the table")
    if errors:
        fail(f"{len(errors)} reading(s) failed:\n  " + "\n  ".join(errors))

    body = [
        BEGIN,
        "",
        f"Read by `tools/maintenance/read-command-writes.py` against the pinned server jar "
        f"(`versions.toml [minecraft]`, sha256 `{sha}`, its inner `server-{version}.jar`), named through "
        f"the server mappings piston-meta publishes for the version (sha1 `{MAPPINGS_SHA1}`), "
        f"with `javap -p -c`. {len(record)} of {len(rows)} row(s) read; for a `none` row, no handler "
        f"named calls any of the {len(WRITES)} write calls the other rows cite.",
        "",
        "| Row | Class | Registered by | Read site | Calls that make it so |",
        "|-----|-------|---------------|-----------|-----------------------|",
    ]
    body += [f"| `{r}` | `{c}` | `{reg}.register` | {site} | {why} |" for r, c, reg, site, why in record]
    body += ["", END]
    text = RECORD.read_text(encoding="utf8")
    if BEGIN not in text or END not in text:
        fail(f"{RECORD.relative_to(ROOT)} holds no `{BEGIN}` … `{END}` section")
    new = text[: text.index(BEGIN)] + "\n".join(body) + text[text.index(END) + len(END):]
    if args.check:
        if new != text:
            fail(f"{RECORD.relative_to(ROOT)} would change; run without --check")
        print(f"read-command-writes: {len(record)} of {len(rows)} row(s) read; the record is current")
        return
    RECORD.write_text(new, encoding="utf8")
    print(f"read-command-writes: {len(record)} of {len(rows)} row(s) read; wrote {RECORD.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
