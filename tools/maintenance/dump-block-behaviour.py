#!/usr/bin/env python3
"""Regenerate the block behaviour table from the PINNED Minecraft server jar.

`crates/dsl/data/block-behaviour-<version>.tsv` is what
`delvewright_dsl::blockshape` reads for what a block does (spec-0146 §6,
spec-0148 §6): one row per block id of the pinned registry, and in it the
behaviour classes of ADR-0041 §4.3. Four columns:

- `set_by` — the inputs of a player that may set a block of this id, drawn from
  `use` (`BlockBehaviour.useWithoutItem`, `BlockBehaviour.useItemOn`), `touch`
  (`BlockBehaviour.entityInside`, `Block.stepOn`, `Block.fallOn`), `strike`
  (`BlockBehaviour.attack`), `shot` (`BlockBehaviour.onProjectileHit`) and `burst`
  (`BlockBehaviour.onExplosionHit`, which a wind charge's burst reaches with
  `Explosion.canTriggerBlocks()` true: `WindCharge.explode` and
  `BreezeWindCharge.explode` pass `Level.ExplosionInteraction.TRIGGER`); `-`
  for none. An input is in the set when one of its hooks, as the block's class
  or an ancestor below `BlockBehaviour` declares it, reaches a call that sets a
  block (`LevelWriter.setBlock`, `removeBlock`, `destroyBlock` or
  `Level.setBlockAndUpdate`, on a receiver assignable to `LevelWriter`) through
  methods of the block's own classes: the class set `dump-redstone.py` reads.
  A call is followed to every method of that set it can dispatch to (the
  declaration it resolves to, and every override below the receiver's class),
  and an `invokedynamic` to the method handle it binds (a lambda body or a
  method reference). A measurement.
- `sets` — for each input of `set_by`, what it sets: the property, the values it
  can set it to, and how the value holds (`stays` until an input sets it again,
  `while` the input lasts, `lapses=<ticks>` by itself), and for a `touch` the
  bodies it counts. The measure is `set_by` itself: every block whose `set_by` is
  not empty. The reading is `SETS`, one declared entry per block class (most
  derived), each with its read site, or the class is in `SETS_UNREAD` and the
  cell says `unread` for every input.
- `self` — what the block does with no signal and no input. Five measures find
  every block the column can concern: a state that carries a fluid
  (`!BlockState.getFluidState().isEmpty()`) is `flows`, qualified by the
  property values that carry it where not every state does; a block class
  assignable to `Fallable` is `falls`; a state the support table
  (`support-<version>.tsv`) gives a support or leaves unjudged is `breaks`; a
  state the game ticks at random (`BlockState.isRandomlyTicking()`) and a class
  whose `BlockBehaviour.onPlace` reaches `ScheduledTickAccess.scheduleTick`
  through its own classes (the walk `set_by` makes) are classed by `TICKS`, one
  declared entry per tick method that runs (the class that declares the block's
  `randomTick` or `tick`), each with its read site, or `unread`. A block no
  measure finds `rests`.
- `kept` — for a block the redstone table (`redstone-<version>.tsv`) marks a
  reader, whether it keeps a state a command or a piece gave it with no signal to
  hold it: `keeps`, `keeps[<property>=<value>]` (it keeps a state whose
  property holds that value, and a state that does not may revert), `reverts`, or
  `unread`. The reading is `KEPT`, one declared entry per reader class, or the
  class is in `KEPT_UNREAD`. `-` for a block that reads no signal.

Each declared list is held to the jar the other way round: the dumper refuses to
write the table while a block its measure found has no entry, or while an entry
names a class no found block has. A pin that adds one cannot regenerate the
table until it is classed. The per-block values a reading needs (a button's
`ticksToStayPressed`, a set type's `canOpenByHand`) are asked of the block's own
object by the Java dumper (`tools/maintenance/behaviour/BehaviourDump.java`).

    tools/maintenance/dump-block-behaviour.py            # rewrite the table
    tools/maintenance/dump-block-behaviour.py --check    # regenerate and diff
    tools/maintenance/dump-block-behaviour.py --check --drop <entry>   # must refuse

The pin, fetch and mapping steps are `dump-collision-tops.py`'s own, and the
block class set, the bytecode read and the mapped names `dump-redstone.py`'s,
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
from typing import Callable

ROOT = pathlib.Path(__file__).resolve().parents[2]
DATA_DIR = ROOT / "crates" / "dsl" / "data"
JAVA_SRC = ROOT / "tools" / "maintenance" / "behaviour" / "BehaviourDump.java"

_spec = importlib.util.spec_from_file_location(
    "dump_redstone", ROOT / "tools" / "maintenance" / "dump-redstone.py"
)
dr = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(dr)
light = dr.light
tops = dr.tops

CLASS_BLOCK = "net.minecraft.world.level.block.Block"
CLASS_LEVEL = "net.minecraft.world.level.Level"
CLASS_LEVEL_WRITER = "net.minecraft.world.level.LevelWriter"
CLASS_TICK_ACCESS = "net.minecraft.world.level.ScheduledTickAccess"
CLASS_FALLABLE = "net.minecraft.world.level.block.Fallable"
CLASS_FLUID_STATE = "net.minecraft.world.level.material.FluidState"
CLASS_SET_TYPE = "net.minecraft.world.level.block.state.properties.BlockSetType"
CLASS_SENSITIVITY = "net.minecraft.world.level.block.state.properties.BlockSetType$PressurePlateSensitivity"

B = "net.minecraft.world.level.block."

# The four inputs of ADR-0041 §4.6 and the game's hooks for each, by the class
# that declares the hook's default.
INPUTS: tuple[tuple[str, tuple[tuple[str, str], ...]], ...] = (
    ("use", ((dr.CLASS_BEHAVIOUR, "useWithoutItem"), (dr.CLASS_BEHAVIOUR, "useItemOn"))),
    ("touch", ((dr.CLASS_BEHAVIOUR, "entityInside"), (CLASS_BLOCK, "stepOn"), (CLASS_BLOCK, "fallOn"))),
    ("strike", ((dr.CLASS_BEHAVIOUR, "attack"),)),
    ("shot", ((dr.CLASS_BEHAVIOUR, "onProjectileHit"),)),
    ("burst", ((dr.CLASS_BEHAVIOUR, "onExplosionHit"),)),
)
SETTERS: tuple[tuple[str, tuple[str, ...]], ...] = (
    (CLASS_LEVEL_WRITER, ("setBlock", "removeBlock", "destroyBlock")),
    (CLASS_LEVEL, ("setBlockAndUpdate",)),
)

# The values a reading asks of the block's own object, each a chain of member
# reads from the block (`BehaviourDump.java`): (label, ((kind, class, member), ...)).
PROBES: tuple[tuple[str, tuple[tuple[str, str, str], ...]], ...] = (
    ("door_by_hand", (("f", B + "DoorBlock", "type"), ("m", CLASS_SET_TYPE, "canOpenByHand"))),
    ("trapdoor_by_hand", (("f", B + "TrapDoorBlock", "type"), ("m", CLASS_SET_TYPE, "canOpenByHand"))),
    ("button_arrows", (("f", B + "ButtonBlock", "type"), ("m", CLASS_SET_TYPE, "canButtonBeActivatedByArrows"))),
    ("button_ticks", (("f", B + "ButtonBlock", "ticksToStayPressed"),)),
    ("plate_ticks", (("m", B + "BasePressurePlateBlock", "getPressedTime"),)),
    (
        "plate_sensitivity",
        (("f", B + "BasePressurePlateBlock", "type"), ("m", CLASS_SET_TYPE, "pressurePlateSensitivity")),
    ),
    ("plate_max_weight", (("f", B + "WeightedPressurePlateBlock", "maxWeight"),)),
)

UNREAD = "unread"

# What each input of `set_by` sets, per block class (most derived). A reading is
# a function of the block's probe values (`PROBES`) returning, per input of its
# `set_by`, `none` (the hook runs and sets nothing of this block, for this
# block's set type) or a list of settings (property, values, hold, by) — `by`
# names the bodies a `touch` counts (`entity`, `living`, `arrow`), `None` for an
# input that is no body. Each note is the call sequence the hooks make, read with
# `javap -c -p` under the pinned mappings.
Setting = tuple[str, tuple[str, ...], str, "str | None"]
Reading = Callable[[dict[str, str]], dict[str, "str | list[Setting]"]]
BOOL = ("true", "false")
HORIZONTAL = ("north", "south", "west", "east")
POWER = tuple(str(i) for i in range(1, 16))


def _by_hand(probe: str) -> Reading:
    def read(p: dict[str, str]) -> dict[str, str | list[Setting]]:
        if p[probe] == "true":
            return {"use": [("open", BOOL, "stays", None)], "burst": [("open", BOOL, "stays", None)]}
        return {"use": "none", "burst": "none"}

    return read


def _button(p: dict[str, str]) -> dict[str, str | list[Setting]]:
    pressed: list[Setting] = [("powered", ("true",), f"lapses={p['button_ticks']}", None)]
    out: dict[str, str | list[Setting]] = {"use": pressed, "burst": pressed}
    out["touch"] = [("powered", ("true",), "while", "arrow")] if p["button_arrows"] == "true" else "none"
    return out


def _plate(p: dict[str, str]) -> dict[str, str | list[Setting]]:
    by = {CLASS_SENSITIVITY + ".EVERYTHING": "entity", CLASS_SENSITIVITY + ".MOBS": "living"}
    return {"touch": [("powered", ("true",), "while", by[p["plate_sensitivity"]])]}


SETS: dict[str, tuple[Reading, str]] = {
    B + "LeverBlock": (
        lambda p: {"use": [("powered", BOOL, "stays", None)], "burst": [("powered", BOOL, "stays", None)]},
        "useWithoutItem calls pull, which cycles POWERED and calls Level.setBlock(pos, state, 3);"
        " nothing schedules it back. onExplosionHit calls pull when Explosion.canTriggerBlocks(),"
        " then BlockBehaviour.onExplosionHit, which removes nothing under TRIGGER_BLOCK",
    ),
    B + "ButtonBlock": (
        _button,
        "useWithoutItem returns CONSUME when POWERED, else press: setValue(POWERED, true),"
        " Level.setBlock, scheduleTick(ticksToStayPressed); tick calls checkPressed, which sets"
        " POWERED to whether an AbstractArrow lies in the shape when"
        " type.canButtonBeActivatedByArrows(), else false. entityInside returns unless"
        " canButtonBeActivatedByArrows() and not POWERED, then checkPressed. onExplosionHit calls"
        " press when Explosion.canTriggerBlocks() and not POWERED",
    ),
    B + "PressurePlateBlock": (
        _plate,
        "BasePressurePlateBlock.entityInside, when the signal is 0, calls checkPressed:"
        " getSignalStrength counts Entity (sensitivity EVERYTHING) or LivingEntity (MOBS) in the"
        " plate's box, setSignalForState sets POWERED, and while it is on scheduleTick(getPressedTime)"
        " re-checks; getPressedTime is 20",
    ),
    B + "WeightedPressurePlateBlock": (
        lambda p: {"touch": [("power", POWER, "while", "entity")]},
        "BasePressurePlateBlock.entityInside and tick as for PressurePlateBlock; getSignalStrength"
        " is ceil(min(Entity count, maxWeight) / maxWeight * 15), so 1 to 15; setSignalForState"
        " sets POWER; getPressedTime is 10",
    ),
    B + "DoorBlock": (
        _by_hand("door_by_hand"),
        "useWithoutItem returns PASS unless type.canOpenByHand(), else cycles OPEN and calls"
        " Level.setBlock(pos, state, 10); nothing schedules it back (docs/reference/doors-by-hand.md)."
        " onExplosionHit calls setOpen(!OPEN) when Explosion.canTriggerBlocks(), HALF is LOWER,"
        " type.canOpenByHand() and not POWERED",
    ),
    B + "TrapDoorBlock": (
        _by_hand("trapdoor_by_hand"),
        "useWithoutItem returns PASS unless type.canOpenByHand(), else toggle: cycles OPEN and"
        " calls Level.setBlock(pos, state, 2). onExplosionHit calls toggle when"
        " Explosion.canTriggerBlocks(), type.canOpenByHand() and not POWERED",
    ),
    B + "FenceGateBlock": (
        lambda p: {
            "use": [("open", BOOL, "stays", None), ("facing", HORIZONTAL, "stays", None)],
            "burst": [("open", BOOL, "stays", None)],
        },
        "useWithoutItem consults no set type: open, it sets OPEN false; shut, it sets OPEN true and,"
        " when the player faces the gate's FACING's opposite, FACING to the player's facing; then"
        " Level.setBlock(pos, state, 10). onExplosionHit, when Explosion.canTriggerBlocks() and not"
        " POWERED, sets OPEN to its negation and calls Level.setBlockAndUpdate; FACING is untouched",
    ),
    B + "WeatheringCopperDoorBlock": (
        _by_hand("door_by_hand"),
        "declares no use or explosion hook: DoorBlock's, as for DoorBlock",
    ),
    B + "WeatheringCopperTrapDoorBlock": (
        _by_hand("trapdoor_by_hand"),
        "declares no use or explosion hook: TrapDoorBlock's, as for TrapDoorBlock",
    ),
    B + "TargetBlock": (
        lambda p: {"shot": [("power", POWER, "lapses=8", None)]},
        "onProjectileHit calls updateRedstoneOutput: getRedstoneStrength is"
        " max(1, ceil(15 * clamp((0.5 - the hit's greatest axis distance from the face centre) / 0.5,"
        " 0, 1))), so 1 to 15; unless a tick is scheduled, setOutputPower sets OUTPUT_POWER and"
        " scheduleTick(20 for an AbstractArrow, 8 for any other projectile); tick sets OUTPUT_POWER"
        " to 0. The hold is the shorter",
    ),
}

# Every other class whose block an input sets: `unread` at this pin (spec-0148
# §6.1 enters the lever, the buttons, the plates and the hand-opened doors,
# trapdoors and gates as read; every other row may stand unread).
SETS_UNREAD: set[str] = {
    B + "BedBlock",
    B + "BeehiveBlock",
    B + "BeetrootBlock",
    B + "BigDripleafBlock",
    B + "CakeBlock",
    B + "CampfireBlock",
    B + "CandleBlock",
    B + "CandleCakeBlock",
    B + "CarrotBlock",
    B + "ChiseledBookShelfBlock",
    B + "ChorusFlowerBlock",
    B + "ComparatorBlock",
    B + "ComposterBlock",
    B + "CopperGolemStatueBlock",
    B + "CropBlock",
    B + "DaylightDetectorBlock",
    B + "DecoratedPotBlock",
    B + "DetectorRailBlock",
    B + "DragonEggBlock",
    B + "FarmBlock",
    B + "FlowerPotBlock",
    B + "FrogspawnBlock",
    B + "LayeredCauldronBlock",
    B + "LecternBlock",
    B + "LightBlock",
    B + "NoteBlock",
    B + "PitcherCropBlock",
    B + "PointedDripstoneBlock",
    B + "PotatoBlock",
    B + "PowderSnowBlock",
    B + "PumpkinBlock",
    B + "RedStoneOreBlock",
    B + "RedStoneWireBlock",
    B + "RepeaterBlock",
    B + "RespawnAnchorBlock",
    B + "SculkShriekerBlock",
    B + "SweetBerryBushBlock",
    B + "TntBlock",
    B + "TorchflowerCropBlock",
    B + "TripWireBlock",
    B + "TurtleEggBlock",
    B + "VaultBlock",
    B + "WaterlilyBlock",
    B + "WeatheringCopperGolemStatueBlock",
    B + "piston.MovingPistonBlock",
}

# What a tick does to its own block, per (class that declares the tick method,
# method) — `randomTick` for a block the game ticks at random, `tick` for one
# that schedules itself on placing: `falls`/`flows`/`breaks` where the tick is
# the measured behaviour; `rests` where it changes nothing of the block; or
# `unread`. Each note is what the method's bytecode calls.
TICKS: dict[tuple[str, str], tuple[str, str]] = {
    (B + "FallingBlock", "tick"): (
        "falls",
        "onPlace calls Level.scheduleTick(pos, this, getDelayAfterPlace()); tick returns unless"
        " FallingBlock.isFree(the state below) and y >= the level's min Y, then"
        " FallingBlockEntity.fall(level, pos, state): the fall Fallable measures",
    ),
}
# Every other tick: `unread` at this pin (spec-0148 §6.1 enters as read only the
# rows the three mechanical measures answer).
TICKS.update(
    {
        (B + c, m): (UNREAD, "not read at this pin")
        for c, m in (
            ("BambooSaplingBlock", "randomTick"),
            ("BambooStalkBlock", "randomTick"),
            ("BeetrootBlock", "randomTick"),
            ("BrushableBlock", "tick"),
            ("BuddingAmethystBlock", "randomTick"),
            ("CactusBlock", "randomTick"),
            ("ChorusFlowerBlock", "randomTick"),
            ("CocoaBlock", "randomTick"),
            ("ComposterBlock", "tick"),
            ("CoralFanBlock", "tick"),
            ("CoralPlantBlock", "tick"),
            ("CoralWallFanBlock", "tick"),
            ("CropBlock", "randomTick"),
            ("DetectorRailBlock", "tick"),
            ("DriedGhastBlock", "randomTick"),
            ("EyeblossomBlock", "randomTick"),
            ("FarmBlock", "randomTick"),
            ("FireBlock", "tick"),
            ("FlowerPotBlock", "randomTick"),
            ("FrogspawnBlock", "tick"),
            ("FrostedIceBlock", "tick"),
            ("GrowingPlantHeadBlock", "randomTick"),
            ("IceBlock", "randomTick"),
            ("LeavesBlock", "randomTick"),
            ("LightningRodBlock", "tick"),
            ("LiquidBlock", "randomTick"),
            ("MagmaBlock", "tick"),
            ("MangrovePropaguleBlock", "randomTick"),
            ("MushroomBlock", "randomTick"),
            ("NetherPortalBlock", "randomTick"),
            ("NetherWartBlock", "randomTick"),
            ("NyliumBlock", "randomTick"),
            ("PitcherCropBlock", "randomTick"),
            ("PointedDripstoneBlock", "randomTick"),
            ("RedStoneOreBlock", "randomTick"),
            ("SaplingBlock", "randomTick"),
            ("ScaffoldingBlock", "tick"),
            ("SnifferEggBlock", "tick"),
            ("SnowLayerBlock", "randomTick"),
            ("SoulSandBlock", "tick"),
            ("SpreadingSnowyDirtBlock", "randomTick"),
            ("StemBlock", "randomTick"),
            ("SugarCaneBlock", "randomTick"),
            ("SweetBerryBushBlock", "randomTick"),
            ("TorchflowerCropBlock", "randomTick"),
            ("TurtleEggBlock", "randomTick"),
            ("VineBlock", "randomTick"),
            ("WeatheringCopperBarsBlock", "randomTick"),
            ("WeatheringCopperBulbBlock", "randomTick"),
            ("WeatheringCopperChainBlock", "randomTick"),
            ("WeatheringCopperChestBlock", "randomTick"),
            ("WeatheringCopperDoorBlock", "randomTick"),
            ("WeatheringCopperFullBlock", "randomTick"),
            ("WeatheringCopperGolemStatueBlock", "randomTick"),
            ("WeatheringCopperGrateBlock", "randomTick"),
            ("WeatheringCopperSlabBlock", "randomTick"),
            ("WeatheringCopperStairBlock", "randomTick"),
            ("WeatheringCopperTrapDoorBlock", "randomTick"),
            ("WeatheringLanternBlock", "randomTick"),
            ("WeatheringLightningRodBlock", "randomTick"),
        )
    }
)

# Whether a reader keeps a state it was given with no signal to hold it, per
# reader class (most derived). `keeps[p=v]` keeps a state whose property `p`
# holds `v`; a state that does not may revert. Each note is the reading method
# the redstone table cites (`dump-redstone.py`'s READINGS), read with `javap -c -p`.
KEPT: dict[str, tuple[str, str]] = {
    B + "DoorBlock": (
        "keeps[powered=false]",
        "neighborChanged: signal = hasNeighborSignal(pos) || hasNeighborSignal(other half); when the"
        " neighbour is no door and signal != POWERED, setBlock(state with POWERED and OPEN = signal);"
        " otherwise nothing. OPEN is compared with nothing",
    ),
    B + "TrapDoorBlock": (
        "keeps[powered=false]",
        "neighborChanged: signal = hasNeighborSignal(pos); when signal != POWERED, OPEN and POWERED"
        " are set to signal; otherwise nothing",
    ),
    B + "FenceGateBlock": (
        "keeps[powered=false]",
        "neighborChanged: signal = hasNeighborSignal(pos); when POWERED != signal, POWERED and OPEN"
        " are set to signal; otherwise nothing",
    ),
    B + "WeatheringCopperDoorBlock": (
        "keeps[powered=false]",
        "declares no neighborChanged: DoorBlock.neighborChanged, as for DoorBlock",
    ),
    B + "WeatheringCopperTrapDoorBlock": (
        "keeps[powered=false]",
        "declares no neighborChanged: TrapDoorBlock.neighborChanged, as for TrapDoorBlock",
    ),
    B + "RedStoneWireBlock": (
        "reverts[power=0]",
        "neighborChanged calls updatePowerStrength, which sets POWER to the strength its"
        " neighbours give whenever the two differ: with no signal, 0",
    ),
    B + "RepeaterBlock": (
        "reverts[powered=false]",
        "DiodeBlock.neighborChanged calls checkTickOnNeighbor, which schedules a tick when"
        " shouldTurnOn differs from POWERED; DiodeBlock.tick sets POWERED to shouldTurnOn: with no"
        " signal, false",
    ),
    B + "ComparatorBlock": (
        "reverts[powered=false]",
        "checkTickOnNeighbor schedules a tick when the output its inputs give differs from the"
        " stored one or shouldTurnOn differs from POWERED; tick calls refreshOutputState, which sets"
        " POWERED to shouldTurnOn: with no signal, false",
    ),
}

# Every other reader class: `unread` at this pin.
KEPT_UNREAD: set[str] = {
    B + "BellBlock",
    B + "BigDripleafBlock",
    B + "CalibratedSculkSensorBlock",
    B + "CommandBlock",
    B + "CopperBulbBlock",
    B + "CrafterBlock",
    B + "DetectorRailBlock",
    B + "DispenserBlock",
    B + "DropperBlock",
    B + "HopperBlock",
    B + "NoteBlock",
    B + "PiglinWallSkullBlock",
    B + "PlayerHeadBlock",
    B + "PlayerWallHeadBlock",
    B + "PoweredRailBlock",
    B + "RailBlock",
    B + "RedstoneLampBlock",
    B + "RedstoneTorchBlock",
    B + "RedstoneWallTorchBlock",
    B + "ShelfBlock",
    B + "SkullBlock",
    B + "StructureBlock",
    B + "TestBlock",
    B + "TntBlock",
    B + "WallSkullBlock",
    B + "WeatheringCopperBulbBlock",
    B + "WitherSkullBlock",
    B + "WitherWallSkullBlock",
    B + "piston.PistonBaseBlock",
}

fail = dr.fail


def _cell_sets(reading: dict[str, str | list[Setting]]) -> list[str]:
    out = []
    for inp, _ in INPUTS:
        if inp not in reading:
            continue
        r = reading[inp]
        if isinstance(r, str):
            out.append(f"{inp}={r}")
            continue
        parts = []
        for prop, vals, hold, by in r:
            parts.append(f"{prop}:{'|'.join(vals)}:{hold}" + (f":{by}" if by else ""))
        out.append(f"{inp}={'&'.join(parts)}")
    return out


def reach(bl, hooks: list[tuple[str, str]], wanted: set[tuple[str, tuple[str, str]]], block: str) -> bool:
    """Whether a hook, as the block's class chain declares it, reaches one of the
    `wanted` (class, method) pairs through methods of the block's own class set,
    every dispatch target and invokedynamic followed: the walk `set_by` makes."""
    cset = set(bl.closure[block])
    chain = bl.block_chain[block]

    def ancestors(c: str) -> list[str]:
        out = []
        k: str | None = c
        while k is not None and k in cset:
            out.append(k)
            k = bl.code[k].super
        return out

    def targets(op: str, recv: str, n: str, d: str) -> list[tuple[str, str, str]]:
        if recv not in cset:
            return []
        out = []
        for k in ancestors(recv):
            if (n, d) in bl.code[k].methods:
                out.append((k, n, d))
                break
        if op in ("invokevirtual", "invokeinterface"):
            for k in cset:
                if k != recv and recv in ancestors(k)[1:] and (n, d) in bl.code[k].methods:
                    out.append((k, n, d))
        return out

    frontier = []
    for n, d in hooks:
        for k in chain:
            if (n, d) in bl.code[k].methods:
                frontier.append((k, n, d))
                break
    seen = set(frontier)
    while frontier:
        k, n, d = frontier.pop()
        if (k, (n, d)) in wanted:
            return True
        for op, r, nn, dd in bl.code[k].methods[(n, d)]:
            for t in targets(op, r, nn, dd):
                if t not in seen:
                    seen.add(t)
                    frontier.append(t)
    return False


def callers(bl, work: pathlib.Path, methods: set[tuple[str, str]], owner: str, tag: str) -> set[tuple[str, tuple[str, str]]]:
    """Every method of every block class that invokes one of `methods` on a
    receiver assignable to `owner`."""
    all_classes = sorted({c for v in bl.closure.values() for c in v})
    receivers = sorted(
        {r for c in all_classes for cs in bl.code[c].methods.values() for (op, r, n, d) in cs if (n, d) in methods}
    )
    if not receivers:
        fail(f"no block class calls any method of {owner}")
    is_owner = dr.assignable(bl.run_cp, work, light.resolve(bl.maps, owner)[0], receivers, tag)
    return {
        (c, m)
        for c in all_classes
        for m, cs in bl.code[c].methods.items()
        if any(op != "indy" and (n, d) in methods and is_owner.get(r, False) for (op, r, n, d) in cs)
    }


def run_facts(
    bl, work: pathlib.Path
) -> tuple[dict[str, list[tuple[dict[str, str], bool, bool]]], dict[str, dict[str, str]]]:
    """The Java dumper's per-state fluid and random-tick facts and per-block probe
    values, keyed by bare block id."""
    maps = bl.maps
    args = []
    args += light.resolve(maps, tops.CLASS_SHARED, methods=["tryDetectVersion"])
    args += light.resolve(maps, tops.CLASS_BOOTSTRAP, methods=["bootStrap"])
    args += light.resolve(maps, tops.CLASS_BLOCK, fields=["BLOCK_STATE_REGISTRY"])
    args += light.resolve(maps, tops.CLASS_STATE_BASE, methods=["getFluidState", "isRandomlyTicking", "getBlock"])
    args += light.resolve(maps, CLASS_FLUID_STATE, methods=["isEmpty"])
    for label, steps in PROBES:
        parts = []
        for kind, cls, member in steps:
            got = (
                light.resolve(maps, cls, fields=[member])
                if kind == "f"
                else light.resolve(maps, cls, methods=[member])
            )
            parts.append(f"{kind}:{got[0]}:{got[1]}")
        args.append(f"{label}={','.join(parts)}")
    classes = work / "classes-behaviour"
    classes.mkdir(exist_ok=True)
    subprocess.run(["javac", "-nowarn", "-cp", bl.run_cp, "-d", str(classes), str(JAVA_SRC)], check=True)
    states_tsv = work / "behaviour-states.tsv"
    blocks_tsv = work / "behaviour-blocks.tsv"
    proc = subprocess.run(
        [
            "java",
            "-Xmx3g",
            "-cp",
            f"{bl.run_cp}:{classes}",
            "dw.BehaviourDump",
            str(states_tsv),
            str(blocks_tsv),
            *args,
        ],
        check=True,
        capture_output=True,
        text=True,
        cwd=work,
    )
    counted = re.search(
        r"DUMPED states=(\d+) blocks=(\d+) fluid-states=(\d+) random-states=(\d+) probe-values=(\d+)", proc.stdout
    )
    if not counted or any(int(counted.group(i)) == 0 for i in range(1, 6)):
        fail(f"the behaviour dumper reported nothing to count: {proc.stdout.strip()!r}")
    sys.stderr.write(f"  behaviour dumper: {counted.group(0)}\n")
    per: dict[str, list[tuple[dict[str, str], bool, bool]]] = collections.defaultdict(list)
    for ln in states_tsv.read_text(encoding="utf8").splitlines():
        s, fl, rnd = ln.rsplit("\t", 2)
        m = tops.STATE_RE.match(s)
        if not m:
            fail(f"unparsable blockstate from the behaviour dumper: {s!r}")
        props = dict(kv.split("=", 1) for kv in m.group(2).split(",")) if m.group(2) else {}
        per[m.group(1)].append((props, fl == "true", rnd == "true"))
    if sum(len(v) for v in per.values()) != int(counted.group(1)) or int(counted.group(1)) != bl.states:
        fail("the behaviour dumper's state lines do not match its count or the redstone dumper's")
    if set(per) != set(bl.per):
        fail("the behaviour dumper and the redstone dumper name different blocks")
    # An enum value comes back as `<obfuscated class>.<constant>`; name the class
    # by the mappings (an enum's constants keep their names in the jar).
    def enum_name(v: str) -> str:
        cls, _, const = v.rpartition(".")
        return f"{bl.cls_names[cls]}.{const}" if cls in bl.cls_names else v

    probes: dict[str, dict[str, str]] = {}
    block_re = re.compile(r"^Block\{minecraft:([a-z0-9_]+)\}$")
    for ln in blocks_tsv.read_text(encoding="utf8").splitlines():
        head, *kvs = ln.split("\t")
        m = block_re.match(head)
        if not m:
            fail(f"unparsable block from the behaviour dumper: {head!r}")
        vals = {}
        for kv in kvs:
            k, v = kv.split("=", 1)
            vals[k] = enum_name(v)
        probes[m.group(1)] = vals
    if set(probes) != set(per):
        fail("the behaviour dumper's block lines and state lines name different blocks")
    return per, probes


def qualifier(states: list[tuple[dict[str, str], bool]]) -> str | None:
    """The property values that select the states where a flag holds: `""` when
    every state does, `None` when none does, else `[p=v]` or `[p=v|w]` over the
    one property that decides it. Refused when no single property decides it."""
    on = [p for p, f in states if f]
    if not on:
        return None
    if len(on) == len(states):
        return ""
    for key in sorted(states[0][0]):
        vals_on = {p[key] for p, f in states if f}
        vals_off = {p[key] for p, f in states if not f}
        if not vals_on & vals_off:
            return f"[{key}={'|'.join(sorted(vals_on))}]"
    fail(f"no single property decides the states {on[:3]}")
    return None


def read_support() -> dict[str, bool]:
    """Per block, whether any state of it needs something beside it to survive
    (`support`) or is one the support table cannot judge (`unjudged`)."""
    out: dict[str, bool] = collections.defaultdict(bool)
    for ln in (DATA_DIR / "support-1.21.11.tsv").read_text(encoding="utf8").splitlines():
        if ln.startswith("#"):
            continue
        name, verdict, _, _ = ln.split("\t")
        if verdict not in ("free", "support", "unjudged"):
            fail(f"support table verdict {verdict!r} is none of three")
        out[name.split("[", 1)[0].removeprefix("minecraft:")] |= verdict != "free"
    return out


def read_readers() -> set[str]:
    """The blocks the redstone table marks a reader (`reads_signal`)."""
    out = set()
    for ln in (DATA_DIR / "redstone-1.21.11.tsv").read_text(encoding="utf8").splitlines():
        if ln.startswith("#"):
            continue
        cols = ln.split("\t")
        if cols[3] == "true":
            out.add(cols[0].removeprefix("minecraft:"))
    return out


def drop_entry(name: str) -> None:
    """Remove one entry of a reading list: the perturbation that proves the
    refusal binds. Refused when no list holds the name."""
    hit = False
    for table in (SETS, KEPT):
        if name in table:
            del table[name]
            hit = True
    for table in (SETS_UNREAD, KEPT_UNREAD):
        if name in table:
            table.discard(name)
            hit = True
    for key in list(TICKS):
        if f"{key[0]}.{key[1]}" == name:
            del TICKS[key]
            hit = True
    if not hit:
        fail(f"--drop {name}: no reading list holds it")
    sys.stderr.write(f"  dropped the reading of {name}\n")


def generate(work: pathlib.Path) -> tuple[str, str]:
    bl = dr.boot(work)
    hooks: dict[str, list[tuple[str, str]]] = {}
    for inp, decls in INPUTS:
        hooks[inp] = []
        for cls, name in decls:
            got = dr.methods_of(bl.mappings, bl.maps, cls, [name])
            if len(got) != 1:
                fail(f"{cls}.{name} is {len(got)} methods in the mappings, not one")
            hooks[inp].extend(sorted(got))
    setters: set[tuple[str, str]] = set()
    for cls, names in SETTERS:
        setters |= dr.methods_of(bl.mappings, bl.maps, cls, names)
    sys.stderr.write(f"  hooks: {hooks}\n  setters: {sorted(setters)}\n")
    sets_calls = callers(bl, work, setters, CLASS_LEVEL_WRITER, "behaviour")
    if not sets_calls:
        fail("no method of any block class sets a block — the bytecode read found nothing")
    all_classes = sorted({c for v in bl.closure.values() for c in v})
    blocks = sorted(bl.block_chain)

    # set_by: the measurement of spec-0146 §6.
    set_by: dict[str, list[str]] = {}
    per_input: collections.Counter = collections.Counter()
    for block in blocks:
        got = [inp for inp, _ in INPUTS if reach(bl, hooks[inp], sets_calls, block)]
        for inp in got:
            per_input[inp] += 1
        set_by[block] = got

    facts, probes = run_facts(bl, work)
    cls_of = {b: bl.cls_names.get(bl.block_chain[b][0]) for b in blocks}
    for b, c in cls_of.items():
        if c is None:
            fail(f"{b}: the mappings name no class {bl.block_chain[b][0]}")

    # sets: the measure is set_by; the reading is SETS.
    found_sets = {b for b in blocks if set_by[b]}
    found_cls = {cls_of[b] for b in found_sets}
    unclassed = sorted(found_cls - set(SETS) - SETS_UNREAD)
    stale = sorted((set(SETS) | SETS_UNREAD) - found_cls)
    if unclassed or stale:
        lines = [
            f"  no entry in SETS: {c} ({', '.join(sorted(b for b in found_sets if cls_of[b] == c))})"
            for c in unclassed
        ]
        lines += [f"  SETS names a class no block an input sets has: {c}" for c in stale]
        fail(
            f"the declared reading of `sets` does not class every block `set_by` found"
            f" ({len(unclassed)} unclassed, {len(stale)} stale):\n" + "\n".join(lines)
        )
    sets_cell: dict[str, str] = {}
    sets_read = sets_unread = 0
    for b in blocks:
        if not set_by[b]:
            sets_cell[b] = "-"
            continue
        c = cls_of[b]
        if c in SETS_UNREAD:
            sets_cell[b] = ";".join(f"{inp}={UNREAD}" for inp in set_by[b])
            sets_unread += 1
            continue
        reading = SETS[c][0](probes[b])
        if set(reading) != set(set_by[b]):
            fail(f"{b}: SETS reads the inputs {sorted(reading)}, set_by measured {set_by[b]}")
        for inp, r in reading.items():
            if isinstance(r, str):
                if r != "none":
                    fail(f"{b}: SETS {inp} is {r!r}, neither `none` nor settings")
                continue
            for prop, vals, _, _ in r:
                have = {p.get(prop) for p, _, _ in facts[b]}
                if not set(vals) <= have:
                    fail(f"{b}: SETS sets {prop} to {vals}, and its states hold {sorted(x for x in have if x)}")
        sets_cell[b] = ";".join(_cell_sets(reading))
        sets_read += 1

    # self: five measures; the two tick measures are read by TICKS.
    support = read_support()
    if set(support) != set(blocks):
        fail("the support table and the registry name different blocks")
    is_fallable = dr.assignable(
        bl.run_cp,
        work,
        light.resolve(bl.maps, CLASS_FALLABLE)[0],
        sorted({bl.block_chain[b][0] for b in blocks}),
        "fallable",
    )
    place_hook = sorted(dr.methods_of(bl.mappings, bl.maps, dr.CLASS_BEHAVIOUR, ["onPlace"]))
    random_hook = sorted(dr.methods_of(bl.mappings, bl.maps, dr.CLASS_BEHAVIOUR, ["randomTick"]))
    tick_hook = sorted(dr.methods_of(bl.mappings, bl.maps, dr.CLASS_BEHAVIOUR, ["tick"]))
    for name, h in (("onPlace", place_hook), ("randomTick", random_hook), ("tick", tick_hook)):
        if len(h) != 1:
            fail(f"BlockBehaviour.{name} is {len(h)} methods, not one")
    schedulers = dr.methods_of(bl.mappings, bl.maps, CLASS_TICK_ACCESS, ["scheduleTick"])
    schedule_calls = callers(bl, work, schedulers, CLASS_TICK_ACCESS, "schedule")

    def declarer(block: str, hook: tuple[str, str]) -> str | None:
        for k in bl.block_chain[block]:
            if hook in bl.code[k].methods:
                return bl.cls_names[k]
        return None

    self_cell: dict[str, str] = {}
    measured: collections.Counter = collections.Counter()
    tick_found: dict[tuple[str, str], list[str]] = collections.defaultdict(list)
    no_declarer: list[str] = []
    self_unread = 0
    for b in blocks:
        tokens: list[str] = []
        q = qualifier([(p, f) for p, f, _ in facts[b]])
        if q is not None:
            tokens.append("flows" + q)
            measured["flows"] += 1
        if is_fallable.get(bl.block_chain[b][0], False):
            tokens.append("falls")
            measured["falls"] += 1
        if support[b]:
            tokens.append("breaks")
            measured["breaks"] += 1
        ticks: list[tuple[str, str]] = []
        if any(r for _, _, r in facts[b]):
            measured["random"] += 1
            d = declarer(b, random_hook[0])
            if d is None:
                no_declarer.append(f"{b}.randomTick")
            else:
                ticks.append((d, "randomTick"))
        if reach(bl, place_hook, schedule_calls, b):
            measured["scheduled"] += 1
            d = declarer(b, tick_hook[0])
            if d is None:
                no_declarer.append(f"{b}.tick")
            else:
                ticks.append((d, "tick"))
        unread = False
        for key in ticks:
            tick_found[key].append(b)
            if key not in TICKS:
                continue
            got = TICKS[key][0]
            if got == UNREAD:
                unread = True
            elif got != "rests" and got not in tokens:
                tokens.append(got)
        if unread:
            tokens.append(UNREAD)
            self_unread += 1
        self_cell[b] = ",".join(tokens) or "rests"
    # A tick with no method to run is the fluid's own: onPlace schedules the
    # fluid, not the block. Held, so a block-tick the chain does not declare
    # cannot pass as one.
    for t in no_declarer:
        if not self_cell[t.rsplit(".", 1)[0]].startswith("flows"):
            fail(f"{t}: a tick is scheduled and the block's chain declares none, and it carries no fluid")
    unclassed_t = sorted(k for k in tick_found if k not in TICKS)
    stale_t = sorted(k for k in TICKS if k not in tick_found)
    if unclassed_t or stale_t:
        lines = [
            f"  no entry in TICKS: {c}.{m} ({', '.join(tick_found[(c, m)])})"
            for c, m in unclassed_t
        ]
        lines += [f"  TICKS names a tick no measured block runs: {c}.{m}" for c, m in stale_t]
        fail(
            f"the declared reading of `self` does not class every tick the measures found"
            f" ({len(unclassed_t)} unclassed, {len(stale_t)} stale):\n" + "\n".join(lines)
        )
    for key, (got, _) in TICKS.items():
        if got not in ("falls", "flows", "breaks", "rests", UNREAD) and not got.startswith("turns:"):
            fail(f"TICKS {key}: {got!r} is no class of `self`")

    # kept: the measure is the redstone table's readers; the reading is KEPT.
    readers = read_readers()
    if not readers <= set(blocks):
        fail(f"the redstone table names readers the registry does not hold: {sorted(readers - set(blocks))[:5]}")
    reader_classes = {cls_of[b] for b in readers}
    unclassed_k = sorted(reader_classes - set(KEPT) - KEPT_UNREAD)
    stale_k = sorted((set(KEPT) | KEPT_UNREAD) - reader_classes)
    if unclassed_k or stale_k:
        lines = [
            f"  no entry in KEPT: {c} ({', '.join(sorted(b for b in readers if cls_of[b] == c))})"
            for c in unclassed_k
        ]
        lines += [f"  KEPT names a class no reader has: {c}" for c in stale_k]
        fail(
            f"the declared reading of `kept` does not class every reader"
            f" ({len(unclassed_k)} unclassed, {len(stale_k)} stale):\n" + "\n".join(lines)
        )
    kept_cell: dict[str, str] = {}
    for b in blocks:
        if b not in readers:
            kept_cell[b] = "-"
            continue
        val = UNREAD if cls_of[b] in KEPT_UNREAD else KEPT[cls_of[b]][0]
        m = re.fullmatch(r"(?:keeps|reverts)\[([a-z_]+)=([a-z0-9_]+)\]", val)
        if m and not any(p.get(m.group(1)) == m.group(2) for p, _, _ in facts[b]):
            fail(f"{b}: KEPT says {val}, and no state of it has {m.group(1)}={m.group(2)}")
        if val not in ("keeps", "reverts", UNREAD) and not m:
            fail(f"{b}: KEPT {val!r} is no class of `kept`")
        kept_cell[b] = val

    rows = [
        (f"minecraft:{b}", ",".join(set_by[b]) or "-", sets_cell[b], self_cell[b], kept_cell[b]) for b in blocks
    ]
    n_entries = len(found_sets)
    n_kept_read = sum(1 for r in rows if r[4] not in ("-", UNREAD))
    n_kept_unread = sum(1 for r in rows if r[4] == UNREAD)
    self_classes: collections.Counter = collections.Counter(
        re.split(r"[\[:]", t, maxsplit=1)[0] for r in rows for t in r[3].split(",")
    )
    jar_sha = hashlib.sha256(bl.jar.read_bytes()).hexdigest()
    map_sha = hashlib.sha1(bl.mappings.read_bytes()).hexdigest()
    head = [
        f"# Behaviour classes of every block of Minecraft Java {bl.version}.",
        "#",
        "# MEASURED and READ, not written (spec-0146 §6, spec-0148 §6.1), one row per block id:",
        "#   set_by  the inputs of a player that may set a block of this id: `use`",
        "#           (BlockBehaviour.useWithoutItem, useItemOn), `touch` (BlockBehaviour.entityInside,",
        "#           Block.stepOn, Block.fallOn), `strike` (BlockBehaviour.attack), `shot`",
        "#           (BlockBehaviour.onProjectileHit), `burst` (BlockBehaviour.onExplosionHit, under a",
        "#           wind charge's burst); `-` for none. An input is in the set when",
        "#           one of its hooks, as the block's class or an ancestor below BlockBehaviour",
        "#           declares it, reaches LevelWriter.setBlock / removeBlock / destroyBlock or",
        "#           Level.setBlockAndUpdate on a receiver assignable to LevelWriter, through",
        "#           methods of the block's own classes (the class set dump-redstone.py reads),",
        "#           every dispatch target and every invokedynamic method handle followed.",
        "#   sets    per input of set_by, `;`-separated: <input>=unread | <input>=none |",
        "#           <input>=<property>:<value>|<value>...:<hold>[:<by>], settings joined by `&`;",
        "#           hold `stays`, `while` the input lasts, or `lapses=<ticks>`; by `entity`,",
        "#           `living` or `arrow`, the bodies a touch counts. Read per block class (the",
        "#           dumper's SETS, each entry with its read site); `-` where set_by is `-`.",
        "#   self    what the block does by itself, `,`-separated: `flows` (a state carries a fluid;",
        "#           [p=v] names the states that do where not all), `falls` (its class is Fallable),",
        "#           `breaks` (the support table gives a state a support or leaves it unjudged),",
        "#           a tick's reading (the dumper's TICKS, per class that declares the randomTick of",
        "#           a randomly ticking state or the tick its onPlace schedules), `unread` where a",
        "#           tick is not read; `rests` when no measure finds the block.",
        "#   kept    for a reader of the redstone table: `keeps`, `keeps[p=v]` (keeps a state whose p",
        "#           is v; any other may revert), `reverts[p=v]` (with no signal it returns to",
        "#           p=v), `reverts` or `unread` (the dumper's KEPT); `-` else.",
        f"#   server jar sha256 {jar_sha}",
        f"#   server mappings sha1 {map_sha}",
        "# Regenerate with tools/maintenance/dump-block-behaviour.py; --check diffs against this file.",
        "#",
        f"# {len(rows)} blocks; {n_entries} set by an input of a player; "
        + ", ".join(f"{inp} {per_input[inp]}" for inp, _ in INPUTS)
        + ";",
        f"# {len(sets_calls)} methods over {len(all_classes)} classes set a block.",
        f"# sets: {len(found_sets)} blocks found, {sets_read} read, {sets_unread} unread;"
        f" {len(SETS)} classes read, {len(SETS_UNREAD)} unread.",
        "# self: the measures found "
        + ", ".join(f"{k} {measured[k]}" for k in ("flows", "falls", "breaks", "random", "scheduled"))
        + f"; {len(tick_found)} tick methods, {sum(1 for v in TICKS.values() if v[0] != UNREAD)} read;"
        + f" {self_unread} rows unread;",
        "#       rows by class: " + ", ".join(f"{k} {self_classes[k]}" for k in sorted(self_classes)) + ".",
        f"# kept: {len(readers)} readers found, {n_kept_read} read, {n_kept_unread} unread;"
        f" {len(KEPT)} classes read, {len(KEPT_UNREAD)} unread.",
        "#",
        "# block<TAB>set_by<TAB>sets<TAB>self<TAB>kept",
    ]
    if no_declarer:
        head.insert(
            -2,
            "# Ticks a block schedules whose chain declares no tick method, each its fluid's (`flows`): "
            + ", ".join(no_declarer)
            + ".",
        )
    body = "\n".join("\t".join(r) for r in rows)
    return bl.version, "\n".join(head) + "\n" + body + "\n"


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--check", action="store_true", help="diff against the committed table")
    ap.add_argument("--work", help="cache directory for the jar and mappings")
    ap.add_argument(
        "--drop",
        metavar="ENTRY",
        help="remove one entry of a reading list (a class, or CLASS.METHOD for a tick) before"
        " generating: a perturbation, under which the dumper must refuse naming the block",
    )
    args = ap.parse_args()
    if args.drop:
        drop_entry(args.drop)
    work = (
        pathlib.Path(args.work).resolve()
        if args.work
        else pathlib.Path(tempfile.mkdtemp(prefix="dwbehaviour-"))
    )
    version, text = generate(work)
    target = DATA_DIR / f"block-behaviour-{version}.tsv"
    if args.check:
        if not target.exists():
            fail(f"{target} does not exist")
        if target.read_text(encoding="utf8") == text:
            print(f"dump-block-behaviour: {target.relative_to(ROOT)} matches the pinned jar")
            return
        sys.exit(f"dump-block-behaviour: {target.relative_to(ROOT)} DISAGREES with the pinned jar")
    target.write_text(text, encoding="utf8")
    print(f"dump-block-behaviour: wrote {target.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
