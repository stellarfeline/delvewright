#!/usr/bin/env python3
"""Regenerate the body table from the PINNED Minecraft server jar.

`crates/delvec/data/body-classes-<version>.tsv` is what `compiler::bodyclass`
reads for what a body of each entity type does (spec-0148 §8.1): one row per
entity type of the pinned registry. Sizes stay in `entity-bodies-<version>.json`;
this table holds what a body does. Five columns, each split as the behaviour
table's are: a mechanical measure finds every type the column can concern, and
a declared reading list classes each one found; the dumper refuses to write
while a type the measure flags has no entry, or while an entry names a type the
measure does not flag.

- `solid` — `yes`: another body cannot pass through it and can stand on it.
  Measure: a class of the type below `Entity` declares
  `Entity.canBeCollidedWith(Entity)` (the game's default answers `false`).
  Flagged types are read by `SOLID`; every other is `no`.
- `moves` — `still`, `falls` (moved by gravity and pushes alone) or `self`.
  Measure: a type assignable to `Mob` or `Projectile` is `self`; every other is
  read by `MOVES`.
- `harms` — `no`, `fights` (a mob that attacks) or `strikes` (it hurts what it
  meets or where it lands). Measure: a type assignable to `Enemy`, or whose
  default attribute supplier carries `attack_damage`, is `fights`; one
  assignable to `Projectile` is `strikes`; every other is read by `HARMS`.
- `changes_blocks` — `no`, `ruled` (only under a world rule the engine holds
  off), or `yes`, with the blocks and the box where the row can state them.
  Measure: a method of the type's own classes calls a block write
  (`LevelWriter.setBlock`, `removeBlock`, `destroyBlock`,
  `Level.setBlockAndUpdate` on a receiver assignable to `LevelWriter`, or
  `Level.explode` on one assignable to `Level`). The own classes are the type's
  class and its ancestors below `Entity`, every class nested in one, and every
  class under `net.minecraft.world.entity` they construct or call statically,
  followed to the end (a goal, a behaviour, a brain's package) but no other
  entity type's class. Flagged types are read by `CHANGES`; every other is `no`.
- `runs_commands` — `no` or `yes`. Measure: a method of the type's own classes
  calls a method of `BaseCommandBlock` or `BaseSpawner`. Flagged types are read
  by `RUNS`; every other is `no`.

A reading entry is a value with its read site, or `UNREAD`; an unread cell takes
the column's most adverse value (`solid: yes`, `moves: self`, `harms: strikes`,
`changes_blocks: yes`, `runs_commands: yes`) and the row says which columns are
unread in its sixth column.

The type's class is read from `EntityType.<clinit>`: each registration's
factory, an `invokedynamic` whose method handle constructs the class or calls a
method that does (`javap -c -p -v`). A type registered with no factory is named
by `FACTORYLESS`. The registry's ids are asked of the running game
(`tools/maintenance/bodyclasses/BodyClassDump.java`) with each type's category
and attack damage, and the two methods must name one set of types.

    tools/maintenance/dump-body-classes.py            # rewrite the table
    tools/maintenance/dump-body-classes.py --check    # regenerate and diff
    tools/maintenance/dump-body-classes.py --check --drop <column>:<type>   # must refuse

The pin, fetch and mapping steps are `dump-collision-tops.py`'s own, and the
bytecode read, the mapped names and the receiver test `dump-redstone.py`'s,
imported, not copied. No obfuscated name is written down here.

Requires a JDK (>= the pin's `javaVersion.majorVersion`, `javap` included) on PATH
and network access. A REGENERATION tool: CI reads the committed table and never
runs this. Run it when the MC pin moves.
"""

from __future__ import annotations

import argparse
import collections
import hashlib
import importlib.util
import pathlib
import re
import subprocess
import sys
import tempfile
import zipfile

ROOT = pathlib.Path(__file__).resolve().parents[2]
DATA_DIR = ROOT / "crates" / "delvec" / "data"
JAVA_SRC = ROOT / "tools" / "maintenance" / "bodyclasses" / "BodyClassDump.java"
REDSTONE_JAVA = ROOT / "tools" / "maintenance" / "collision" / "RedstoneDump.java"

_spec = importlib.util.spec_from_file_location(
    "dump_redstone", ROOT / "tools" / "maintenance" / "dump-redstone.py"
)
dr = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(dr)
light = dr.light
tops = dr.tops

E = "net.minecraft.world.entity."
CLASS_ENTITY = E + "Entity"
CLASS_ENTITY_TYPE = E + "EntityType"
CLASS_MOB = E + "Mob"
CLASS_PROJECTILE = E + "projectile.Projectile"
CLASS_ENEMY = E + "monster.Enemy"
CLASS_LEVEL = "net.minecraft.world.level.Level"
CLASS_LEVEL_WRITER = "net.minecraft.world.level.LevelWriter"
CLASS_BUILTIN = "net.minecraft.core.registries.BuiltInRegistries"
CLASS_REGISTRY = "net.minecraft.core.Registry"
CLASS_CATEGORY = E + "MobCategory"
CLASS_DEFAULTS = E + "ai.attributes.DefaultAttributes"
CLASS_SUPPLIER = E + "ai.attributes.AttributeSupplier"
CLASS_ATTRIBUTES = E + "ai.attributes.Attributes"
CLASS_COMMAND_BLOCK = "net.minecraft.world.level.BaseCommandBlock"
CLASS_SPAWNER = "net.minecraft.world.level.BaseSpawner"
BLOCK_PKG = "net.minecraft.world.level.block."

UNREAD = "UNREAD"

# A type registered with no factory (`EntityType.Builder.createNothing`): the
# class the game makes its bodies of, by the call that makes them.
FACTORYLESS: dict[str, tuple[str, str]] = {
    "minecraft:player": (
        "net.minecraft.server.level.ServerPlayer",
        "PlayerList.placeNewPlayer receives the ServerPlayer the login made; no factory makes one",
    ),
}


# The readings, per column, keyed by type id: (value, read site). The read site
# is the class and method read with `javap -c -p` under the pinned mappings, and
# what the bytecode does there. Types grouped under one note share its read site;
# each id is still its own entry, so a pin that adds a type adds no entry.
def _each(ids: str, value: str, note: str) -> dict[str, tuple[str, str]]:
    return {f"minecraft:{i}": (value, note) for i in ids.split()}


_BOATS = (
    "acacia_boat acacia_chest_boat bamboo_chest_raft bamboo_raft birch_boat birch_chest_boat cherry_boat"
    " cherry_chest_boat dark_oak_boat dark_oak_chest_boat jungle_boat jungle_chest_boat mangrove_boat"
    " mangrove_chest_boat oak_boat oak_chest_boat pale_oak_boat pale_oak_chest_boat spruce_boat spruce_chest_boat"
)
SOLID: dict[str, tuple[str, str]] = {
    **_each(_BOATS, "yes", "AbstractBoat.canBeCollidedWith returns true (iconst_1)"),
    **_each("shulker", "yes", "Shulker.canBeCollidedWith returns isAlive()"),
    **_each(
        "happy_ghast",
        "yes",
        "HappyGhast.canBeCollidedWith returns false for a baby or an unharnessed ghast and true for a"
        " harnessed one standing still or carrying a player above it: read at its most solid",
    ),
}

_STILL_NOTE = "no method of its class chain below Entity calls Entity.move or applies gravity: {}"
MOVES: dict[str, tuple[str, str]] = {
    **_each("block_display item_display text_display", "still", _STILL_NOTE.format("Display.tick interpolates only")),
    **_each("marker", "still", _STILL_NOTE.format("Marker declares tick as nothing")),
    **_each(
        "lightning_bolt",
        "still",
        _STILL_NOTE.format("LightningBolt.tick counts its life down, plays its sound and strikes where it stands"),
    ),
    **_each("interaction", "still", _STILL_NOTE.format("Interaction.tick calls none")),
    **_each(
        "item_frame glow_item_frame",
        "still",
        "BlockAttachedEntity.tick only checks survives() and drops the frame; ItemFrame.move, called"
        " from outside (a push), drops it rather than moving it",
    ),
    **_each(
        "armor_stand mannequin",
        "falls",
        "no Mob: no goal or brain moves it; LivingEntity.travel moves it by gravity and pushes"
        " (handleRelativeFrictionAndCalculateMovement calls Entity.move)",
    ),
    **_each("item", "falls", "ItemEntity.tick calls applyGravity, then Entity.move"),
    **_each("falling_block", "falls", "FallingBlockEntity.tick calls applyGravity, then Entity.move"),
    **_each("player", "self", "a member: the player steers it"),
    **_each(
        _BOATS,
        "self",
        "AbstractBoat.tick calls controlBoat, which a passenger steers, and floatBoat, then Entity.move:"
        " read as moving by itself, since its passenger moves it",
    ),
    **_each(
        "minecart",
        "self",
        "AbstractMinecart.move follows a rail and is pushed along it by a powered rail with no input,"
        " then Entity.move",
    ),
}
for _i in (
    "area_effect_cloud chest_minecart command_block_minecart end_crystal evoker_fangs experience_orb eye_of_ender"
    " furnace_minecart hopper_minecart leash_knot ominous_item_spawner painting spawner_minecart"
    " tnt tnt_minecart"
).split():
    MOVES[f"minecraft:{_i}"] = (UNREAD, "not read at this pin")

_NO_HARM = (
    "no Enemy, and its default supplier carries no attack_damage, which Mob.doHurtTarget reads;"
    " {}"
)
HARMS: dict[str, tuple[str, str]] = {
    **_each(
        "block_display item_display text_display marker interaction",
        "no",
        "no method of its class chain below Entity calls hurtServer, hurtOrSimulate, addEffect or explode",
    ),
    **_each(
        "armor_stand mannequin",
        "no",
        "no Mob, so no goal or brain attacks; LivingEntity's hurtServer calls are on itself"
        " (pushEntities' cramming, baseTick's suffocation, kill)",
    ),
    **_each(
        "item_frame glow_item_frame item",
        "no",
        "no method of its class chain below Entity hurts another body: ItemFrame.hurtServer and"
        " BlockAttachedEntity.skipAttackInteraction are its own being hit",
    ),
    **_each(
        "pig villager zombie_horse bat chicken cod salmon donkey horse",
        "no",
        _NO_HARM.format("its goals and brain construct no projectile and call no explode"),
    ),
    **_each(
        "tadpole",
        "no",
        _NO_HARM.format(
            "its brain (TadpoleAi) panics, follows and swims, and no class it constructs calls"
            " Mob.doHurtTarget, a projectile's constructor or explode"
        ),
    ),
    **_each(
        _BOATS + " minecart",
        "no",
        "no method of its class chain below Entity calls hurtServer, hurtOrSimulate, addEffect or explode:"
        " AbstractBoat and AbstractMinecart push another body (Entity.push) and hurt none",
    ),
    **_each(
        "lightning_bolt",
        "strikes",
        "LightningBolt.tick calls Entity.thunderHit on every body in its box (three cells out, three below,"
        " nine above), which hurts it with the lightning bolt damage source and sets it alight",
    ),
    **_each(
        "falling_block",
        "strikes",
        "FallingBlockEntity.causeFallDamage hurts every living body in its box with the block's fall"
        " damage source",
    ),
}
for _i in (
    "area_effect_cloud armadillo camel camel_husk chest_minecart command_block_minecart copper_golem cow"
    " end_crystal evoker_fangs experience_orb eye_of_ender furnace_minecart glow_squid happy_ghast"
    " hopper_minecart leash_knot llama mooshroom mule ominous_item_spawner painting pufferfish"
    " sheep skeleton_horse sniffer snow_golem spawner_minecart squid strider tnt tnt_minecart"
    " trader_llama tropical_fish turtle wandering_trader"
).split():
    HARMS[f"minecraft:{_i}"] = (UNREAD, "not read at this pin")

# The block writes every LivingEntity holds: a wither rose where a body the
# wither killed dies (createWitherRose, which reads GameRules.MOB_GRIEFING first
# and writes nothing when it is false), and a bed's OCCUPIED set and cleared
# around sleep (startSleeping, the stopSleeping lambda), which only a player
# (Player.startSleepInBed) and a villager's brain (SleepInBed) start.
_LIVING_SITES = frozenset(
    {
        "net.minecraft.world.entity.LivingEntity.createWitherRose",
        "net.minecraft.world.entity.LivingEntity.lambda$stopSleeping$23",
        "net.minecraft.world.entity.LivingEntity.startSleeping",
    }
)
_LIVING_ONLY = (
    "allay armadillo armor_stand axolotl bat blaze bogged breeze camel camel_husk cat cave_spider chicken cod"
    " cow creaking dolphin donkey elder_guardian endermite ghast giant glow_squid goat guardian"
    " happy_ghast hoglin horse iron_golem llama magma_cube mannequin mooshroom mule nautilus ocelot"
    " panda parched parrot phantom pig polar_bear pufferfish salmon shulker"
    " skeleton skeleton_horse slime sniffer spider squid stray strider tadpole trader_llama tropical_fish vex"
    " wandering_trader warden witch wither_skeleton wolf zoglin zombie_horse zombie_nautilus"
)
_DOOR_BREAKERS = "drowned husk zombie zombie_villager zombified_piglin"
CHANGES: dict[str, tuple[str, str]] = {
    **_each(
        _LIVING_ONLY,
        "ruled",
        "only LivingEntity's writes: createWitherRose reads GameRules.MOB_GRIEFING and writes nothing"
        " when it is false; startSleeping and stopSleeping set a bed's OCCUPIED, and its own classes"
        " never start a sleep",
    ),
    **_each(
        _DOOR_BREAKERS,
        "ruled",
        "LivingEntity's writes as above; BreakDoorGoal.canUse and RemoveBlockGoal.canUse return false"
        " unless GameRules.MOB_GRIEFING; DoorInteractGoal.setOpen, BreakDoorGoal's superclass's, is"
        " called by OpenDoorGoal alone, which its goals do not construct",
    ),
    **_each(
        "vindicator",
        "yes:doors_by_hand:frame+1",
        "LivingEntity's writes as above; Vindicator.registerGoals constructs VindicatorBreakDoorGoal, a"
        " BreakDoorGoal whose canUse returns false unless GameRules.MOB_GRIEFING, and"
        " AbstractIllager$RaiderOpenDoorGoal, an OpenDoorGoal that opens and closes, by"
        " DoorInteractGoal.setOpen, a door on its path that DoorBlock.isWoodenDoor admits",
    ),
    **_each(
        "villager",
        "yes:doors_by_hand|beds:frame+48",
        "LivingEntity's writes as above, and its brain's: SleepInBed starts a sleep in the bed its HOME"
        " memory names, acquired by AcquirePoi within 48 cells, and startSleeping sets that bed's OCCUPIED;"
        " InteractWithDoor opens and closes a door on its path that DoorBlock.isWoodenDoor admits (a"
        " DoorBlock whose set type canOpenByHand) by DoorBlock.setOpen; HarvestFarmland's"
        " checkExtraStartConditions returns false unless GameRules.MOB_GRIEFING",
    ),
    **_each(
        "lightning_bolt",
        "yes:lightning_rod|weathering_copper:frame+9",
        "LightningBolt.powerLightningRod calls LightningRodBlock.onLightningStrike, which sets POWERED on a rod"
        " at its strike position (the cell beneath it, getStrikePosition); clearCopperOnLightningStrike sets a"
        " WeatheringCopper block there to its first state (WeatheringCopper.getFirst) and walks three to five"
        " times, each walk one to eight steps from there into BlockPos.randomInCube(random, 10, pos, 1), setting"
        " each WeatheringCopper block it steps on to its previous state (the randomStepCleaningCopper lambda):"
        " every cell within eight of the strike position; spawnFire writes nothing unless"
        " ServerLevel.canSpreadFireAround, which every delve's fire_spread_radius_around_player of 0 answers false",
    ),
    **_each(
        "frog",
        "yes:frogspawn:frame+1",
        "LivingEntity's writes as above, and its brain's: FrogAi constructs TryLaySpawnOnWaterNearLand with"
        " Blocks.FROGSPAWN, whose behaviour runs only while the IS_PREGNANT memory is present (set by breeding)"
        " and the frog is on the ground and out of water; for each horizontal side of the cell beneath it,"
        " where that cell's collision shape has an empty top face and its fluid is water, it sets the cell"
        " above (the frog's own height, one cell to the side) to frogspawn when that cell is air",
    ),
    **_each(
        "falling_block",
        "yes:carried:column",
        "FallingBlockEntity.tick lays the block it carries (its BlockState) where it lands, in the column"
        " beneath where it is made; FallingBlockEntity.fall clears the cell it falls from",
    ),
}
CHANGE_SITES: dict[str, frozenset[str]] = {
    **{f"minecraft:{i}": _LIVING_SITES for i in _LIVING_ONLY.split()},
    **{
        f"minecraft:{i}": _LIVING_SITES
        | {
            "net.minecraft.world.entity.ai.goal.BreakDoorGoal.tick",
            "net.minecraft.world.entity.ai.goal.DoorInteractGoal.setOpen",
            "net.minecraft.world.entity.ai.goal.RemoveBlockGoal.tick",
        }
        for i in _DOOR_BREAKERS.split()
    },
    "minecraft:vindicator": _LIVING_SITES
    | {
        "net.minecraft.world.entity.ai.goal.BreakDoorGoal.tick",
        "net.minecraft.world.entity.ai.goal.DoorInteractGoal.setOpen",
    },
    "minecraft:villager": _LIVING_SITES
    | {
        "net.minecraft.world.entity.ai.behavior.HarvestFarmland.tick",
        "net.minecraft.world.entity.ai.behavior.InteractWithDoor.closeDoorsThatIHaveOpenedOrPassedThrough",
        "net.minecraft.world.entity.ai.behavior.InteractWithDoor.lambda$create$3",
    },
    "minecraft:lightning_bolt": frozenset(
        {
            "net.minecraft.world.entity.LightningBolt.clearCopperOnLightningStrike",
            "net.minecraft.world.entity.LightningBolt.lambda$randomStepCleaningCopper$2",
            "net.minecraft.world.entity.LightningBolt.powerLightningRod",
            "net.minecraft.world.entity.LightningBolt.spawnFire",
        }
    ),
    "minecraft:frog": _LIVING_SITES
    | {"net.minecraft.world.entity.ai.behavior.TryLaySpawnOnWaterNearLand.lambda$create$0"},
    "minecraft:falling_block": frozenset(
        {
            "net.minecraft.world.entity.item.FallingBlockEntity.fall",
            "net.minecraft.world.entity.item.FallingBlockEntity.tick",
        }
    ),
}
for _i in (
    "bee blaze breeze_wind_charge copper_golem creeper end_crystal ender_dragon enderman fireball fox"
    " lingering_potion player rabbit ravager sheep silverfish small_fireball snow_golem"
    " splash_potion tnt tnt_minecart turtle wind_charge wither wither_skull evoker illusioner"
    " pillager piglin piglin_brute acacia_chest_boat bamboo_chest_raft birch_chest_boat cherry_chest_boat"
    " chest_minecart dark_oak_chest_boat jungle_chest_boat mangrove_chest_boat oak_chest_boat"
    " pale_oak_chest_boat spruce_chest_boat"
).split():
    CHANGES.setdefault(f"minecraft:{_i}", (UNREAD, "not read at this pin"))

RUNS: dict[str, tuple[str, str]] = {
    **_each(
        "command_block_minecart",
        "yes",
        "MinecartCommandBlock holds a BaseCommandBlock and runs its command when activated by a rail",
    ),
    **_each(
        "spawner_minecart",
        "yes",
        "MinecartSpawner holds a BaseSpawner, which makes bodies every tick it runs",
    ),
}

COLUMNS = ("solid", "moves", "harms", "changes_blocks", "runs_commands")
ADVERSE = {"solid": "yes", "moves": "self", "harms": "strikes", "changes_blocks": "yes", "runs_commands": "yes"}
VALUES = {
    "solid": ("no", "yes"),
    "moves": ("still", "falls", "self"),
    "harms": ("no", "fights", "strikes"),
    "changes_blocks": ("no", "ruled", "yes"),
    "runs_commands": ("no", "yes"),
}
READINGS = {"solid": SOLID, "moves": MOVES, "harms": HARMS, "changes_blocks": CHANGES, "runs_commands": RUNS}

INVOKE_ANY_RE = re.compile(r"\b(new|invokestatic)\s+#\d+(?:,\s+\d+)?\s+//\s+(?:class|(?:Interface)?Method)\s+([\w$/.]+)")


def fail(msg: str) -> None:
    sys.exit(f"dump-body-classes: {msg}")


def javap_v(inner_jar: str, cls: str, work: pathlib.Path) -> str:
    return subprocess.run(
        ["javap", "-c", "-p", "-v", "-cp", inner_jar, cls], check=True, capture_output=True, text=True, cwd=work
    ).stdout


def type_classes(inner_jar: str, entity_type: str, work: pathlib.Path) -> dict[str, set[str]]:
    """Per registered id, every class the registration's factory constructs or
    returns, read from `EntityType.<clinit>` and the `EntityType` methods it
    reaches (`javap -c -p -v`): a `new`, a constructor handle, or the return type
    of a static factory handle on another class."""
    text = javap_v(inner_jar, entity_type, work).splitlines()
    methods: dict[tuple[str, str], list[str]] = {}
    bsm: dict[int, list[tuple[str, str, str, str]]] = collections.defaultdict(list)
    cur = head = None
    in_bsm = False
    idx = None
    for ln in text:
        if ln.startswith("BootstrapMethods:"):
            in_bsm = True
            continue
        if in_bsm:
            hb = dr.BSM_HEAD_RE.match(ln)
            if hb:
                idx = int(hb.group(1))
                continue
            a = dr.BSM_ARG_RE.match(ln)
            if a and idx is not None:
                bsm[idx].append((a.group(1), (a.group(2) or entity_type).replace("/", "."), a.group(3).strip('"'), a.group(4)))
            continue
        if dr.METHOD_HEAD_RE.match(ln) or ln.strip() == "static {};":
            head = ln.strip()
            continue
        d = dr.DESC_RE.match(ln)
        if d and head is not None:
            name = "<clinit>" if head == "static {};" else head.split("(", 1)[0].split()[-1]
            cur = (name, d.group(1))
            methods[cur] = []
            head = None
            continue
        if cur is not None and re.match(r"^\s+\d+: ", ln):
            methods[cur].append(ln)

    def scan(code: list[str], seen: set) -> set[str]:
        out: set[str] = set()
        for ln in code:
            m = re.search(r"\bnew\s+#\d+\s+// class ([\w$/.]+)", ln)
            if m:
                out.add(m.group(1).replace("/", "."))
            m = re.search(r"invokedynamic\s+#\d+,\s+0\s+// InvokeDynamic #(\d+):", ln)
            if m:
                for kind, c, n, d in bsm[int(m.group(1))]:
                    if kind == "newInvokeSpecial":
                        out.add(c)
                    elif c == entity_type and (n, d) in methods and (n, d) not in seen:
                        seen.add((n, d))
                        out |= scan(methods[(n, d)], seen)
                    elif kind == "invokeStatic" and c != entity_type:
                        r = re.search(r"\)L([\w$/.]+);$", d)
                        if r:
                            out.add(r.group(1).replace("/", "."))
            m = re.search(r"invokestatic\s+#\d+\s+// Method ([\w$<>]+):(\(\S*)", ln)
            if m and (m.group(1), m.group(2)) in methods and (m.group(1), m.group(2)) not in seen:
                seen.add((m.group(1), m.group(2)))
                out |= scan(methods[(m.group(1), m.group(2))], seen)
        return out

    clinit = methods.get(("<clinit>", "()V"))
    if not clinit:
        fail("javap shows no EntityType.<clinit>")
    out: dict[str, set[str]] = {}
    pending: str | None = None
    buf: list[str] = []
    for ln in clinit:
        m = re.search(r"// String (\S+)$", ln)
        if m and pending is None:
            pending = m.group(1)
        buf.append(ln)
        m = re.search(rf"putstatic\s+#\d+\s+// Field \w+:L{re.escape(entity_type)};", ln)
        if m:
            if pending is None:
                fail("an EntityType field is filled with no string id before it")
            out[f"minecraft:{pending}"] = scan(buf, set())
            pending = None
            buf = []
    if not out:
        fail("found zero registrations in EntityType.<clinit>")
    return out


def generate(work: pathlib.Path) -> tuple[str, str]:
    version, jar, mappings, classpath, maps = tops.prepare(work)
    inner_jar = classpath.split(":")[0]
    cls_names, method_names = dr.mapped_names(mappings, maps)
    obf = {k: v[0] for k, v in maps.items()}

    # The registry, asked of the running game.
    args = []
    args += light.resolve(maps, tops.CLASS_SHARED, methods=["tryDetectVersion"])
    args += light.resolve(maps, tops.CLASS_BOOTSTRAP, methods=["bootStrap"])
    args += light.resolve(maps, CLASS_BUILTIN, fields=["ENTITY_TYPE"])
    args += light.resolve(maps, CLASS_REGISTRY, methods=["getKey"])
    args += light.resolve(maps, CLASS_ENTITY_TYPE, methods=["getCategory"])
    args += light.resolve(maps, CLASS_CATEGORY, methods=["getName"])
    args += light.resolve(maps, CLASS_DEFAULTS, methods=["hasSupplier", "getSupplier"])
    args += light.resolve(maps, CLASS_SUPPLIER, methods=["hasAttribute"])
    args += light.resolve(maps, CLASS_ATTRIBUTES, fields=["ATTACK_DAMAGE"])
    classes = work / "classes-bodyclasses"
    classes.mkdir(exist_ok=True)
    subprocess.run(
        ["javac", "-nowarn", "-cp", classpath, "-d", str(classes), str(JAVA_SRC), str(REDSTONE_JAVA)], check=True
    )
    run_cp = f"{classpath}:{classes}"
    table = work / "bodyclasses.tsv"
    proc = subprocess.run(
        ["java", "-Xmx3g", "-cp", run_cp, "dw.BodyClassDump", str(table), *args],
        check=True,
        capture_output=True,
        text=True,
        cwd=work,
    )
    counted = re.search(r"DUMPED types=(\d+) attack-damage=(\d+)", proc.stdout)
    if not counted or int(counted.group(1)) == 0 or int(counted.group(2)) == 0:
        fail(f"the dumper reported nothing to count: {proc.stdout.strip()!r}")
    sys.stderr.write(f"  dumper: {counted.group(0)}\n")
    runtime: dict[str, tuple[str, bool]] = {}
    for ln in table.read_text(encoding="utf8").splitlines():
        ident, cat, hits = ln.split("\t")
        runtime[ident] = (cat, hits == "true")
    if len(runtime) != int(counted.group(1)):
        fail(f"the dumper counted {counted.group(1)} types and wrote {len(runtime)}")

    # The class of each type, read from EntityType.<clinit>.
    made = type_classes(inner_jar, obf[CLASS_ENTITY_TYPE], work)
    if set(made) != set(runtime):
        fail(
            f"EntityType.<clinit> registers {sorted(set(made) - set(runtime))[:5]} the registry lacks,"
            f" and the registry holds {sorted(set(runtime) - set(made))[:5]} it does not register"
        )
    candidates = sorted({c for cs in made.values() for c in cs})
    entity_obf = obf[CLASS_ENTITY]
    is_entity = dr.assignable(run_cp, work, entity_obf, candidates, "entity")
    type_class: dict[str, str] = {}
    for ident, cs in sorted(made.items()):
        es = sorted(c for c in cs if is_entity.get(c, False))
        if ident in FACTORYLESS:
            if es:
                fail(f"{ident}: FACTORYLESS names it, and its registration makes {es}")
            type_class[ident] = obf[FACTORYLESS[ident][0]]
            continue
        if len(es) != 1:
            fail(f"{ident}: its registration makes {len(es)} entity classes {[cls_names.get(c, c) for c in es]}, not one")
        type_class[ident] = es[0]
    stale = sorted(set(FACTORYLESS) - set(made))
    if stale:
        fail(f"FACTORYLESS names types the registry does not hold: {stale}")

    # Each type's class chain below Entity and its own class set.
    with zipfile.ZipFile(inner_jar) as z:
        entries = [n[: -len(".class")].replace("/", ".") for n in z.namelist() if n.endswith(".class")]
    nested: dict[str, list[str]] = collections.defaultdict(list)
    for e in entries:
        if "$" in e:
            nested[e.split("$", 1)[0]].append(e)
    entry_set = set(entries)
    code: dict[str, dr.ClassCode] = {}

    def load(names: list[str]) -> None:
        want = sorted({n for n in names if n not in code and n in entry_set})
        if want:
            code.update(dr.read_bytecode(inner_jar, want, work))

    chains: dict[str, list[str]] = {}
    frontier = sorted(set(type_class.values()))
    load(frontier)
    while True:
        supers = sorted({code[c].super for c in code if code[c].super and code[c].super not in code} - {entity_obf})
        supers = [s for s in supers if s in entry_set]
        if not supers:
            break
        load(supers)
    for ident, c in type_class.items():
        chain = []
        k: str | None = c
        while k is not None and k != entity_obf:
            if k not in code:
                fail(f"{ident}: its class chain leaves the jar at {cls_names.get(k, k)} before Entity")
            chain.append(k)
            k = code[k].super
        if k != entity_obf:
            fail(f"{ident}: {cls_names.get(c, c)} does not descend from Entity")
        chains[ident] = chain

    # Every entity-type class, so the own class set never crosses into another type.
    all_entity_classes = set()
    for ch in chains.values():
        all_entity_classes |= set(ch)
    own_cache: dict[str, set[str]] = {}

    def mapped(c: str) -> str:
        return cls_names.get(c, c)

    def own(ident: str) -> set[str]:
        start = set(chains[ident])
        for c in list(start):
            start |= set(nested.get(c, []))
        out = set(start)
        todo = sorted(out)
        load(todo)
        while todo:
            nxt = []
            for c in todo:
                if c not in code:
                    continue
                for calls in code[c].methods.values():
                    for op, r, n, d in calls:
                        if op not in ("invokestatic", "invokespecial") or r in out:
                            continue
                        if not mapped(r).startswith(E) or r in all_entity_classes:
                            continue
                        out.add(r)
                        for k in nested.get(r, []):
                            if k not in out:
                                out.add(k)
                                nxt.append(k)
                        nxt.append(r)
            load(nxt)
            todo = nxt
        return out

    # Measures.
    mob = dr.assignable(run_cp, work, obf[CLASS_MOB], sorted(set(type_class.values())), "mob")
    projectile = dr.assignable(run_cp, work, obf[CLASS_PROJECTILE], sorted(set(type_class.values())), "projectile")
    enemy = dr.assignable(run_cp, work, obf[CLASS_ENEMY], sorted(set(type_class.values())), "enemy")
    collide = dr.methods_of(mappings, maps, CLASS_ENTITY, ["canBeCollidedWith"])
    writes = dr.methods_of(mappings, maps, CLASS_LEVEL_WRITER, ["setBlock", "removeBlock", "destroyBlock"])
    writes |= dr.methods_of(mappings, maps, CLASS_LEVEL, ["setBlockAndUpdate"])
    explodes = dr.methods_of(mappings, maps, CLASS_LEVEL, ["explode"])
    owns = {ident: own(ident) for ident in sorted(type_class)}
    every_own = sorted({c for s in owns.values() for c in s if c in code})
    # A block class's method that writes a block itself (DoorBlock.setOpen): a
    # call to one from the type's own classes is a write the type makes.
    block_classes = sorted(c for c in entries if cls_names.get(c, "").startswith(BLOCK_PKG))
    load(block_classes)
    receivers = sorted(
        {
            r
            for c in every_own + block_classes
            for cs in code[c].methods.values()
            for (op, r, n, d) in cs
            if (n, d) in writes | explodes
        }
    )
    is_writer = dr.assignable(run_cp, work, obf[CLASS_LEVEL_WRITER], receivers, "writer")
    is_level = dr.assignable(run_cp, work, obf[CLASS_LEVEL], receivers, "level")
    cmd_classes = {obf[CLASS_COMMAND_BLOCK], obf[CLASS_SPAWNER]}

    def direct(op: str, r: str, n: str, d: str) -> bool:
        return op != "indy" and (
            ((n, d) in writes and is_writer.get(r, False)) or ((n, d) in explodes and is_level.get(r, False))
        )

    block_writers = {
        (c, m) for c in block_classes for m, cs in code[c].methods.items() if any(direct(*x) for x in cs)
    }

    def via_block(op: str, r: str, n: str, d: str) -> bool:
        k: str | None = r
        while op != "indy" and k is not None and k in code and cls_names.get(k, "").startswith(BLOCK_PKG):
            if (n, d) in code[k].methods:
                return (k, (n, d)) in block_writers
            k = code[k].super
        return False

    def write_sites(c: str) -> set[str]:
        return {
            f"{mapped(c)}.{method_names.get((c, m[0], m[1]), m[0])}"
            for m, cs in code[c].methods.items()
            if any(direct(*x) or via_block(*x) for x in cs)
        }

    def runs(c: str) -> bool:
        return any(op != "indy" and r in cmd_classes for cs in code[c].methods.values() for (op, r, n, d) in cs)

    flagged: dict[str, set[str]] = {col: set() for col in COLUMNS}
    sites: dict[str, set[str]] = {}
    measured: dict[str, dict[str, str]] = {ident: {} for ident in type_class}
    for ident, c in type_class.items():
        if any(m in code[k].methods for k in chains[ident] for m in collide):
            flagged["solid"].add(ident)
        else:
            measured[ident]["solid"] = "no"
        if mob.get(c) or projectile.get(c):
            measured[ident]["moves"] = "self"
        else:
            flagged["moves"].add(ident)
        if enemy.get(c) or runtime[ident][1]:
            measured[ident]["harms"] = "fights"
        elif projectile.get(c):
            measured[ident]["harms"] = "strikes"
        else:
            flagged["harms"].add(ident)
        own_code = [k for k in owns[ident] if k in code]
        found = set().union(*(write_sites(k) for k in own_code))
        if found:
            flagged["changes_blocks"].add(ident)
            sites[ident] = found
        else:
            measured[ident]["changes_blocks"] = "no"
        if any(runs(k) for k in own_code):
            flagged["runs_commands"].add(ident)
        else:
            measured[ident]["runs_commands"] = "no"

    # Each declared reading list held to its measure.
    problems = []
    for col in COLUMNS:
        table = READINGS[col]
        for ident in sorted(flagged[col] - set(table)):
            problems.append(f"  no entry in {col}: {ident} ({mapped(type_class[ident])})")
        for ident in sorted(set(table) - flagged[col]):
            problems.append(f"  {col} names a type its measure does not flag: {ident}")
        for ident, (val, _) in table.items():
            if val != UNREAD and val.split(":", 1)[0] not in VALUES[col]:
                problems.append(f"  {col} {ident}: {val!r} is no value of the column")
    # A read changes_blocks entry accounts for every write site its own classes
    # hold, by name: a site the reading did not see refuses it.
    for ident, (val, _) in CHANGES.items():
        if val == UNREAD or ident not in sites:
            continue
        said = CHANGE_SITES.get(ident, frozenset())
        if said != sites[ident]:
            problems.append(
                f"  changes_blocks {ident}: the reading accounts for {sorted(said)}, its own classes write"
                f" blocks at {sorted(sites[ident])}"
            )
    if problems:
        fail(
            f"the declared readings do not class every type the measures flag ({len(problems)}):\n"
            + "\n".join(problems)
        )

    rows = []
    counts: dict[str, collections.Counter] = {col: collections.Counter() for col in COLUMNS}
    unread_rows = 0
    for ident in sorted(type_class):
        cells = []
        unread = []
        for col in COLUMNS:
            if col in measured[ident]:
                v = measured[ident][col]
            else:
                v = READINGS[col][ident][0]
                if v == UNREAD:
                    unread.append(col)
                    v = ADVERSE[col]
            counts[col][v.split(":", 1)[0]] += 1
            cells.append(v)
        unread_rows += bool(unread)
        rows.append((ident, *cells, ",".join(unread) or "-"))

    jar_sha = hashlib.sha256(jar.read_bytes()).hexdigest()
    map_sha = hashlib.sha1(mappings.read_bytes()).hexdigest()
    head = [
        f"# What a body of every entity type of Minecraft Java {version} does.",
        "#",
        "# MEASURED and READ, not written (spec-0148 §8.1), one row per entity type:",
        "#   solid           yes: another body cannot pass through it and can stand on it. Measure: a",
        "#                   class of the type below Entity declares Entity.canBeCollidedWith(Entity).",
        "#   moves           still, falls (gravity and pushes alone) or self. Measure: assignable to Mob",
        "#                   or Projectile is self.",
        "#   harms           no, fights or strikes. Measure: assignable to Enemy, or a default supplier",
        "#                   carrying attack_damage, is fights; assignable to Projectile is strikes.",
        "#   changes_blocks  no, ruled (only under a world rule the engine holds off) or yes[:<blocks>:<box>].",
        "#                   Measure: the type's own classes call LevelWriter.setBlock / removeBlock /",
        "#                   destroyBlock, Level.setBlockAndUpdate or Level.explode.",
        "#   runs_commands   no or yes. Measure: the type's own classes call BaseCommandBlock or BaseSpawner.",
        "#   unread          the columns no reading classes, each at its most adverse value; `-` for none.",
        "# A column's measure answers it, or the dumper's declared reading for the type does (each",
        "# entry with its read site). The type's class is its registration's factory in",
        "# EntityType.<clinit>; the registry's ids are the running game's.",
        f"#   server jar sha256 {jar_sha}",
        f"#   server mappings sha1 {map_sha}",
        "# Regenerate with tools/maintenance/dump-body-classes.py; --check diffs against this file.",
        "#",
        f"# {len(rows)} entity types; {unread_rows} rows with an unread column.",
    ]
    for col in COLUMNS:
        table = READINGS[col]
        n_read = sum(1 for v, _ in table.values() if v != UNREAD)
        head.append(
            f"# {col}: measure flags {len(flagged[col])}, {n_read} read, {len(flagged[col]) - n_read} unread;"
            f" values " + ", ".join(f"{k} {counts[col][k]}" for k in sorted(counts[col])) + "."
        )
    head += ["#", "# type<TAB>solid<TAB>moves<TAB>harms<TAB>changes_blocks<TAB>runs_commands<TAB>unread"]
    body = "\n".join("\t".join(r) for r in rows)
    return version, "\n".join(head) + "\n" + body + "\n"


def drop_entry(spec: str) -> None:
    """Remove one entry of a reading list: the perturbation that proves the
    refusal binds. Refused when no list holds it."""
    col, _, ident = spec.partition(":")
    ident = ident if ident.startswith("minecraft:") else f"minecraft:{ident}"
    if col not in READINGS or ident not in READINGS[col]:
        fail(f"--drop {spec}: no reading list holds it")
    del READINGS[col][ident]
    sys.stderr.write(f"  dropped the {col} reading of {ident}\n")


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--check", action="store_true", help="diff against the committed table")
    ap.add_argument("--work", help="cache directory for the jar and mappings")
    ap.add_argument(
        "--drop",
        metavar="COLUMN:TYPE",
        help="remove one entry of a reading list before generating: a perturbation, under which the"
        " dumper must refuse naming the type",
    )
    args = ap.parse_args()
    if args.drop:
        drop_entry(args.drop)
    work = (
        pathlib.Path(args.work).resolve()
        if args.work
        else pathlib.Path(tempfile.mkdtemp(prefix="dwbodyclasses-"))
    )
    version, text = generate(work)
    target = DATA_DIR / f"body-classes-{version}.tsv"
    if args.check:
        if not target.exists():
            fail(f"{target} does not exist")
        if target.read_text(encoding="utf8") == text:
            print(f"dump-body-classes: {target.relative_to(ROOT)} matches the pinned jar")
            return
        sys.exit(f"dump-body-classes: {target.relative_to(ROOT)} DISAGREES with the pinned jar")
    target.write_text(text, encoding="utf8")
    print(f"dump-body-classes: wrote {target.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
