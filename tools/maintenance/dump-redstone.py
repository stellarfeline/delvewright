#!/usr/bin/env python3
"""Regenerate the redstone table from the PINNED Minecraft server jar.

`crates/dsl/data/redstone-<version>.tsv` is what `delvewright_dsl::blockshape`
reads when the compiler asks what a signal can reach (spec-0100 §4.2,
spec-0146 §2): which blocks conduct a strong signal, which are signal sources,
which read a signal at all, which sources only pass on what they receive, and
which readers also ask at the cell above them. Three columns are measurements
and two are readings held against the jar:

- `conductor` — the game's own `BlockState.isRedstoneConductor(EmptyBlockGetter.INSTANCE,
  BlockPos.ZERO)` over every state, set against `isCollisionShapeFullBlock` (the
  game's default): `shape` when the two agree on every state, else `always` or
  `never`; a block that is none of the three is refused.
- `signal_source` — `BlockState.isSignalSource()` over every state: `true` when
  any state is one (the over-approximation the containment rule wants).
- `reads_signal` — whether any method of the block's class or an ancestor below
  `BlockBehaviour`, of its block-entity class and ancestors below `BlockEntity`
  when it is an `EntityBlock`, or of a class nested in any of them, invokes one
  of `SignalGetter`'s seven methods on a receiver assignable to `SignalGetter`;
  read from `javap -c -p -v` of the bundled server jar, the seven methods'
  obfuscated names and descriptors resolved from the mappings.
- `relay` — for a source, the state in which it emits nothing, when it is a
  relay (a source that emits only what it receives): `power=0`, `powered=false`;
  `-` for every other block. Written from `RELAYS`, one declared entry per
  source class.
- `reads_above` — a reader one of whose reading methods asks whether the cell
  above it is powered. Written from `READINGS`, one declared entry per method
  that invokes a `SignalGetter` read.

The two declared lists are readings, not reflections, so they are held to the
jar the other way round: the dumper finds every method of every block's class
set that invokes a `SignalGetter` read and every source's block class, and it
refuses to write a table while one of them has no entry, or while an entry names
a method or class the jar no longer has. A pin that adds a reader or a source
cannot regenerate the table until that block is read.

    tools/maintenance/dump-redstone.py            # rewrite the table
    tools/maintenance/dump-redstone.py --check    # regenerate and diff

The pin, fetch, mapping steps are `dump-collision-tops.py`'s own, imported, not
copied. No obfuscated name is written down here or in the Java dumper
(`tools/maintenance/collision/RedstoneDump.java`). The block class set, the
bytecode read and the mapped method names are this module's, imported by
`dump-block-behaviour.py`.

Requires a JDK (>= the pin's `javaVersion.majorVersion`, `javap` included) on PATH
and network access. A REGENERATION tool: CI reads the committed table and never
runs this. Run it when the MC pin moves.
"""

from __future__ import annotations

import argparse
import collections
import dataclasses
import hashlib
import importlib.util
import pathlib
import re
import subprocess
import sys
import tempfile
import zipfile

ROOT = pathlib.Path(__file__).resolve().parents[2]
JAVA_SRC = ROOT / "tools" / "maintenance" / "collision" / "RedstoneDump.java"
DATA_DIR = ROOT / "crates" / "dsl" / "data"

_spec = importlib.util.spec_from_file_location(
    "dump_collision_tops", ROOT / "tools" / "maintenance" / "dump-collision-tops.py"
)
tops = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(tops)
light = tops.light

CLASS_DIRECTION = "net.minecraft.core.Direction"
CLASS_BEHAVIOUR = "net.minecraft.world.level.block.state.BlockBehaviour"
CLASS_ENTITY_BLOCK = "net.minecraft.world.level.block.EntityBlock"
CLASS_BLOCK_ENTITY = "net.minecraft.world.level.block.entity.BlockEntity"
CLASS_SIGNAL_GETTER = "net.minecraft.world.level.SignalGetter"
SIGNAL_METHODS = (
    "getSignal",
    "getDirectSignal",
    "getDirectSignalTo",
    "getControlInputSignal",
    "hasSignal",
    "hasNeighborSignal",
    "getBestNeighborSignal",
)
PRIMITIVE = {
    "int": "I",
    "boolean": "Z",
    "void": "V",
    "long": "J",
    "byte": "B",
    "short": "S",
    "char": "C",
    "float": "F",
    "double": "D",
}

B = "net.minecraft.world.level.block."

# Where a reading method asks for a signal, read in the pinned jar's bytecode of
# that method (spec-0146 §2, §11 R2–R4):
#   own        `hasNeighborSignal` / `getBestNeighborSignal` of the block's own
#              cell, or the signal one face neighbour sends toward it
#   above      the same of the cell above the block, or of that cell's neighbours
#   half       a door's other half, itself a door cell judged as one
#   placement  `getStateForPlacement` / `setPlacedBy`: a player placing the
#              block, which a delve does not have
# `reads_above` is true for a block one of whose classes holds a method read as
# `above`. Keyed by the mapped class and method name; every overload of the name
# in that class is the one entry. Each note is the call sequence the method's
# bytecode makes, by mapped name.
OWN = ("own",)
PLACE = ("placement",)
READINGS: dict[tuple[str, str], tuple[tuple[str, ...], str]] = {
    (B + "AbstractSkullBlock", "getStateForPlacement"): (PLACE, "hasNeighborSignal(context.getClickedPos())"),
    (B + "AbstractSkullBlock", "neighborChanged"): (OWN, "hasNeighborSignal(pos), then setBlock(pos)"),
    (B + "BaseRailBlock", "updateDir"): (OWN, "hasNeighborSignal(pos) into RailState.place"),
    (B + "BellBlock", "neighborChanged"): (OWN, "hasNeighborSignal(pos), then setBlock(pos)"),
    (B + "BigDripleafBlock", "entityInside"): (OWN, "hasNeighborSignal(pos)"),
    (B + "BigDripleafBlock", "neighborChanged"): (OWN, "hasNeighborSignal(pos)"),
    (B + "BigDripleafBlock", "tick"): (OWN, "hasNeighborSignal(pos)"),
    (B + "CommandBlock", "neighborChanged"): (OWN, "hasNeighborSignal(pos)"),
    (B + "CommandBlock", "setPlacedBy"): (PLACE, "hasNeighborSignal(pos) on placing"),
    (B + "CopperBulbBlock", "checkAndFlip"): (OWN, "hasNeighborSignal(pos), then setBlock(pos)"),
    (B + "CrafterBlock", "getStateForPlacement"): (PLACE, "hasNeighborSignal(context.getClickedPos())"),
    (B + "CrafterBlock", "neighborChanged"): (OWN, "hasNeighborSignal(pos), then setBlock(pos)"),
    (B + "DiodeBlock", "getAlternateSignal"): (
        OWN,
        "getControlInputSignal of pos.relative(facing.getClockWise()) and of"
        " pos.relative(facing.getCounterClockWise()): the two face neighbours beside it",
    ),
    (B + "DiodeBlock", "getInputSignal"): (
        OWN,
        "getSignal(pos.relative(facing), facing): the face neighbour behind it",
    ),
    (B + "DispenserBlock", "neighborChanged"): (
        ("own", "above"),
        "hasNeighborSignal(pos) || hasNeighborSignal(pos.above())",
    ),
    (B + "DoorBlock", "getStateForPlacement"): (
        PLACE,
        "hasNeighborSignal(pos) || hasNeighborSignal(pos.above()) on placing",
    ),
    (B + "DoorBlock", "neighborChanged"): (
        ("own", "half"),
        "hasNeighborSignal(pos) || hasNeighborSignal(pos.relative(half == LOWER ? UP : DOWN))",
    ),
    (B + "FenceGateBlock", "getStateForPlacement"): (PLACE, "hasNeighborSignal(context.getClickedPos())"),
    (B + "FenceGateBlock", "neighborChanged"): (OWN, "hasNeighborSignal(pos), then setBlock(pos)"),
    (B + "HopperBlock", "checkPoweredState"): (OWN, "hasNeighborSignal(pos), then setBlock(pos)"),
    (B + "NoteBlock", "neighborChanged"): (OWN, "hasNeighborSignal(pos), then setBlock(pos)"),
    (B + "PoweredRailBlock", "isSameRailWithPower"): (
        OWN,
        "hasNeighborSignal of a rail cell on its line that holds the same block: a powered rail"
        " itself a reader judged at its own cell",
    ),
    (B + "PoweredRailBlock", "updateState"): (OWN, "hasNeighborSignal(pos), then setBlock(pos)"),
    (B + "RedStoneWireBlock", "getBlockSignal"): (OWN, "getBestNeighborSignal(pos)"),
    (B + "RedstoneLampBlock", "getStateForPlacement"): (PLACE, "hasNeighborSignal(context.getClickedPos())"),
    (B + "RedstoneLampBlock", "neighborChanged"): (OWN, "hasNeighborSignal(pos), then setBlock(pos)"),
    (B + "RedstoneLampBlock", "tick"): (OWN, "hasNeighborSignal(pos)"),
    (B + "RedstoneTorchBlock", "hasNeighborSignal"): (OWN, "hasSignal(pos.below(), DOWN): the block it stands on"),
    (B + "RedstoneWallTorchBlock", "hasNeighborSignal"): (
        OWN,
        "hasSignal(pos.relative(facing.getOpposite())): the block it hangs on",
    ),
    (B + "ShelfBlock", "getStateForPlacement"): (PLACE, "hasNeighborSignal(context.getClickedPos())"),
    (B + "ShelfBlock", "neighborChanged"): (OWN, "hasNeighborSignal(pos), then setBlock(pos)"),
    (B + "StructureBlock", "neighborChanged"): (OWN, "hasNeighborSignal(pos) into StructureBlockEntity.setPowered"),
    (B + "TestBlock", "neighborChanged"): (OWN, "hasNeighborSignal(pos) into TestBlockEntity.setPowered"),
    (B + "TntBlock", "neighborChanged"): (OWN, "hasNeighborSignal(pos), then removeBlock(pos)"),
    (B + "TntBlock", "onPlace"): (OWN, "hasNeighborSignal(pos), then removeBlock(pos)"),
    (B + "TrapDoorBlock", "getStateForPlacement"): (PLACE, "hasNeighborSignal(context.getClickedPos())"),
    (B + "TrapDoorBlock", "neighborChanged"): (OWN, "hasNeighborSignal(pos), then setBlock(pos)"),
    (B + "entity.CalibratedSculkSensorBlockEntity$VibrationUser", "getBackSignal"): (
        OWN,
        "getSignal(pos.relative(facing.getOpposite())): the face neighbour behind it",
    ),
    (B + "piston.PistonBaseBlock", "getNeighborSignal"): (
        ("own", "above"),
        "hasSignal(pos.relative(d), d) for every d but its facing, then hasSignal of"
        " pos.above().relative(d) for every d but DOWN",
    ),
}

# Every class of a signal source's block, and whether it is a relay: the state in
# which it emits nothing, or None for a source that can emit with no signal
# reaching it (spec-0146 §2). Keyed by the mapped block class (most derived).
# Each note is what the class's `getSignal` (or the ancestor's it inherits)
# returns, read in its bytecode.
_STATE = "getSignal returns from its own state"
RELAYS: dict[str, tuple[str | None, str]] = {
    B + "ButtonBlock": (None, _STATE + " (POWERED), which a use or an arrow sets"),
    B + "CalibratedSculkSensorBlock": (None, "getSignal returns SculkSensorBlock.getSignal's, from its own POWER"),
    B + "ComparatorBlock": (
        None,
        "getOutputSignal returns ComparatorBlockEntity.getOutputSignal: what stands behind it can"
        " turn it on with no signal (spec-0146 §12)",
    ),
    B + "DaylightDetectorBlock": (None, _STATE + " (POWER), which the daylight sets"),
    B + "DetectorRailBlock": (None, _STATE + " (POWERED), which a minecart sets"),
    B + "JukeboxBlock": (None, "getSignal returns from JukeboxBlockEntity.getSongPlayer().isPlaying()"),
    B + "LecternBlock": (None, _STATE + " (POWERED), which turning a page sets"),
    B + "LeverBlock": (None, _STATE + " (POWERED), which a use sets"),
    B + "LightningRodBlock": (None, _STATE + " (POWERED), which a strike sets"),
    B + "ObserverBlock": (None, _STATE + " (POWERED), which a change it watches sets"),
    B + "PoweredBlock": (None, "getSignal returns 15 in every state"),
    B + "PressurePlateBlock": (None, "getSignalForState returns from its own POWERED, which a body sets"),
    B + "RedStoneWireBlock": (
        "power=0",
        "getSignal returns 0 when POWER is 0, else POWER toward a connected side; POWER is set from"
        " getBestNeighborSignal and wire beside it (DefaultRedstoneWireEvaluator)",
    ),
    B + "RedstoneTorchBlock": (None, _STATE + " (LIT), lit with no signal reaching it"),
    B + "RedstoneWallTorchBlock": (None, _STATE + " (LIT), lit with no signal reaching it"),
    B + "RepeaterBlock": (
        "powered=false",
        "DiodeBlock.getSignal returns 0 unless POWERED; DiodeBlock.shouldTurnOn is"
        " getInputSignal(...) > 0, the face neighbour behind it",
    ),
    B + "SculkSensorBlock": (None, _STATE + " (POWER), which a vibration sets"),
    B + "TargetBlock": (None, _STATE + " (POWER), which a projectile sets"),
    B + "TrappedChestBlock": (None, "getSignal returns from ChestBlockEntity.getOpenCount, which a use sets"),
    B + "TripWireHookBlock": (None, _STATE + " (POWERED), which a body on the string sets"),
    B + "WeatheringLightningRodBlock": (None, "inherits LightningRodBlock.getSignal, from its own POWERED"),
    B + "WeightedPressurePlateBlock": (None, "getSignalForState returns from its own POWER, which bodies set"),
}

INVOKE_RE = re.compile(
    r"^\s+\d+: (invoke(?:virtual|special|static|interface))\s+#\d+(?:,\s+\d+)?\s+"
    r"//\s+(?:Interface)?Method (?:([\w$/.]+)\.)?(\"?[\w$<>]+\"?):(\(\S*)"
)
INDY_RE = re.compile(r"^\s+\d+: invokedynamic\s+#\d+,\s+\d+\s+//\s+InvokeDynamic #(\d+):")
BSM_HEAD_RE = re.compile(r"^  (\d+): #\d+ ")
BSM_ARG_RE = re.compile(r"^\s+#\d+ REF_(\w+) (?:([\w$/.]+)\.)?(\"?[\w$<>]+\"?):(\(\S*)$")
CLASS_HEAD_RE = re.compile(
    r"^(?:(?:public|protected|private|abstract|final|static|sealed|non-sealed|strictfp)\s+)*"
    r"(class|interface|enum|record)\s+([\w$.]+)(?:<.*?>)?(?:\s+extends\s+([\w$.]+))?"
)
METHOD_HEAD_RE = re.compile(r"^  \S.*\(.*\)(?: throws [\w$., ]+)?;$")
DESC_RE = re.compile(r"^    descriptor: (\S+)$")
MAPPED_METHOD_RE = re.compile(r"^(?:\d+:\d+:)?(\S+) ([\w$<>]+)\(([^)]*)\) -> (\S+)$")


def fail(msg: str) -> None:
    sys.exit(f"{pathlib.Path(sys.argv[0]).name}: {msg}")


def obf_type(java: str, classes: dict[str, str]) -> str:
    """A mapped Java type name as a JVM descriptor in the obfuscated jar."""
    dims = java.count("[]")
    base = java.replace("[]", "")
    if base in PRIMITIVE:
        d = PRIMITIVE[base]
    elif base in classes:
        d = "L" + classes[base].replace(".", "/") + ";"
    else:
        d = "L" + base.replace(".", "/") + ";"
    return "[" * dims + d


def _descriptor(ret: str, params: str, classes: dict[str, str]) -> str:
    return "(" + "".join(obf_type(p, classes) for p in params.split(",") if p) + ")" + obf_type(ret, classes)


def methods_of(mappings: pathlib.Path, maps, cls: str, names) -> set[tuple[str, str]]:
    """The named methods of one mapped class as (obfuscated name, obfuscated
    descriptor), every overload, read from the mappings by mapped name. Refused
    when the class lacks one of them."""
    classes = {k: v[0] for k, v in maps.items()}
    out: set[tuple[str, str]] = set()
    seen: set[str] = set()
    inside = False
    for raw in mappings.read_text(encoding="utf8").splitlines():
        if raw.startswith("#"):
            continue
        if raw[:1] not in (" ", "\t"):
            inside = raw.startswith(cls + " -> ")
            continue
        if not inside:
            continue
        m = MAPPED_METHOD_RE.match(raw.strip())
        if not m or m.group(2) not in names:
            continue
        ret, name, params, obf = m.groups()
        out.add((obf, _descriptor(ret, params, classes)))
        seen.add(name)
    missing = set(names) - seen
    if missing:
        fail(f"mappings have no {cls} method {sorted(missing)}")
    return out


def signal_methods(mappings: pathlib.Path, maps) -> set[tuple[str, str]]:
    """The seven `SignalGetter` methods, every overload."""
    return methods_of(mappings, maps, CLASS_SIGNAL_GETTER, SIGNAL_METHODS)


def mapped_names(mappings: pathlib.Path, maps) -> tuple[dict[str, str], dict[tuple[str, str, str], str]]:
    """The mapped name of every obfuscated class, and of every obfuscated method
    as (class, name, descriptor) — the reverse of the mappings, so a finding is
    reported and declared by the name a reader of the game's source knows."""
    classes = {k: v[0] for k, v in maps.items()}
    cls_names = {v: k for k, v in classes.items()}
    out: dict[tuple[str, str, str], str] = {}
    current: str | None = None
    for raw in mappings.read_text(encoding="utf8").splitlines():
        if raw.startswith("#"):
            continue
        if raw[:1] not in (" ", "\t"):
            m = re.match(r"^(\S+) -> (\S+):$", raw)
            current = m.group(2) if m else None
            continue
        if current is None:
            continue
        m = MAPPED_METHOD_RE.match(raw.strip())
        if m:
            ret, name, params, obf = m.groups()
            out[(current, obf, _descriptor(ret, params, classes))] = name
    return cls_names, out


@dataclasses.dataclass
class ClassCode:
    """One class as `javap -c -p -v` prints it: its kind, its superclass, and per
    declared method (name, descriptor) every call it makes — `invoke*` with its
    receiver, name and descriptor, and `indy` for each method handle an
    `invokedynamic` of it binds (a lambda body or a method reference)."""

    kind: str
    super: str | None
    methods: dict[tuple[str, str], list[tuple[str, str, str, str]]]


def read_bytecode(inner_jar: str, names: list[str], work: pathlib.Path) -> dict[str, ClassCode]:
    """Every named class's methods and calls, from `javap -c -p -v` of the
    bundled server jar."""
    out: dict[str, ClassCode] = {}
    batch = 150
    for i in range(0, len(names), batch):
        chunk = names[i : i + batch]
        proc = subprocess.run(
            ["javap", "-c", "-p", "-v", "-cp", inner_jar, *chunk],
            check=True,
            capture_output=True,
            text=True,
            cwd=work,
        )
        cur: ClassCode | None = None
        cname: str | None = None
        body = False
        bsm = False
        method: tuple[str, str] | None = None
        header: str | None = None
        indys: dict[tuple[str, str], list[int]] = collections.defaultdict(list)
        bootstrap: dict[int, list[tuple[str, str, str, str]]] = collections.defaultdict(list)
        bsm_index: int | None = None

        def close() -> None:
            if cur is None:
                return
            for meth, idxs in indys.items():
                for ix in idxs:
                    cur.methods[meth].extend(bootstrap.get(ix, []))

        for ln in proc.stdout.splitlines():
            if ln.startswith("Classfile "):
                close()
                cur, cname, body, bsm, method = None, None, False, False, None
                indys = collections.defaultdict(list)
                bootstrap = collections.defaultdict(list)
                continue
            if cur is None:
                h = CLASS_HEAD_RE.match(ln)
                if h:
                    cname = h.group(2)
                    sup = h.group(3) if h.group(1) != "interface" else None
                    cur = ClassCode(h.group(1), sup, {})
                    out[cname] = cur
                continue
            if not body:
                if ln == "{":
                    body = True
                elif ln == "BootstrapMethods:":
                    bsm = True
                elif bsm:
                    hb = BSM_HEAD_RE.match(ln)
                    if hb:
                        bsm_index = int(hb.group(1))
                        continue
                    a = BSM_ARG_RE.match(ln)
                    if a and bsm_index is not None:
                        recv = (a.group(2) or cname).replace("/", ".")
                        bootstrap[bsm_index].append(("indy", recv, a.group(3).strip('"'), a.group(4)))
                    elif not ln.startswith("  "):
                        bsm = False
                continue
            if ln == "}":
                body = False
                method = None
                continue
            if METHOD_HEAD_RE.match(ln):
                header = ln
                continue
            d = DESC_RE.match(ln)
            if d and header is not None:
                if header.strip() == "static {};":
                    method = ("<clinit>", d.group(1))
                    cur.methods.setdefault(method, [])
                elif "(" in header:
                    word = header.split("(", 1)[0].split()[-1]
                    if word == cname:
                        name = "<init>"
                    else:
                        name = word
                    method = (name, d.group(1))
                    cur.methods.setdefault(method, [])
                header = None
                continue
            if ln.strip() == "static {};":
                header = ln
                continue
            if method is None:
                continue
            m = INVOKE_RE.match(ln)
            if m:
                # javap leaves the receiver out when it is the class itself.
                recv = (m.group(2) or cname).replace("/", ".")
                cur.methods[method].append((m.group(1), recv, m.group(3).strip('"'), m.group(4)))
                continue
            y = INDY_RE.match(ln)
            if y:
                indys[method].append(int(y.group(1)))
        close()
    missing = [n for n in names if n not in out]
    if missing:
        fail(f"javap printed no class for {len(missing)} name(s): {missing[:5]}")
    return out


def assignable(run_cp: str, work: pathlib.Path, target: str, names: list[str], tag: str) -> dict[str, bool]:
    """Whether each named class is assignable to `target`, asked of the JVM."""
    cand_in = work / f"{tag}-receivers.txt"
    cand_out = work / f"{tag}-receivers-assignable.tsv"
    cand_in.write_text("\n".join(names) + "\n", encoding="utf8")
    proc = subprocess.run(
        ["java", "-cp", run_cp, "dw.RedstoneDump", "assignable", target, str(cand_in), str(cand_out)],
        check=True,
        capture_output=True,
        text=True,
        cwd=work,
    )
    assigned = re.search(r"ASSIGNABLE names=(\d+) assignable=(\d+)", proc.stdout)
    if not assigned or int(assigned.group(2)) == 0:
        fail(f"no receiver is assignable to {target}: {proc.stdout.strip()!r}")
    sys.stderr.write(f"  receivers of {tag}: {assigned.group(0)}\n")
    return {n: v == "true" for n, v in (ln.split("\t") for ln in cand_out.read_text(encoding="utf8").splitlines())}


@dataclasses.dataclass
class Blocks:
    """The pinned jar booted once: every block's states and class set, and the
    bytecode of every class in any of those sets."""

    version: str
    jar: pathlib.Path
    mappings: pathlib.Path
    maps: dict
    inner_jar: str
    run_cp: str
    states: int
    per: dict[str, list[tuple[dict[str, str], tuple]]]
    block_chain: dict[str, list[str]]
    entity_chain: dict[str, list[str]]
    made_none: list[str]
    closure: dict[str, list[str]]
    code: dict[str, ClassCode]
    cls_names: dict[str, str]
    method_names: dict[tuple[str, str, str], str]

    def name(self, cls: str, meth: tuple[str, str]) -> tuple[str, str]:
        """The mapped (class, method) of an obfuscated method; refused when the
        mappings do not name it, so nothing obfuscated is ever declared."""
        c = self.cls_names.get(cls)
        n = self.method_names.get((cls, meth[0], meth[1]))
        if meth[0] in ("<init>", "<clinit>"):
            n = meth[0]
        if c is None or n is None:
            fail(f"the mappings name no method {cls}.{meth[0]}{meth[1]}")
        return c, n


def boot(work: pathlib.Path) -> Blocks:
    """Fetch and verify the pin, run the Java dumper's `states` mode, and read the
    bytecode of every block's class set: the block class and its ancestors below
    `BlockBehaviour`, its block-entity class and ancestors below `BlockEntity`,
    and every class nested in any of them."""
    version, jar, mappings, classpath, maps = tops.prepare(work)
    inner_jar = classpath.split(":")[0]
    args = []
    args += light.resolve(maps, tops.CLASS_SHARED, methods=["tryDetectVersion"])
    args += light.resolve(maps, tops.CLASS_BOOTSTRAP, methods=["bootStrap"])
    args += light.resolve(maps, tops.CLASS_BLOCK, fields=["BLOCK_STATE_REGISTRY"], methods=["isFaceFull"])
    args += light.resolve(
        maps,
        tops.CLASS_STATE_BASE,
        methods=[
            "getCollisionShape",
            "isRedstoneConductor",
            "isCollisionShapeFullBlock",
            "isSignalSource",
            "getBlock",
        ],
    )
    args += light.resolve(maps, tops.CLASS_EMPTY_GETTER, fields=["INSTANCE"])
    args += light.resolve(maps, tops.CLASS_BLOCKPOS, fields=["ZERO"])
    args += light.resolve(maps, CLASS_DIRECTION, fields=["DOWN", "UP", "NORTH", "SOUTH", "WEST", "EAST"])
    args += light.resolve(maps, CLASS_BEHAVIOUR)
    args += light.resolve(maps, CLASS_ENTITY_BLOCK, methods=["newBlockEntity"])
    args += light.resolve(maps, CLASS_BLOCK_ENTITY)
    sys.stderr.write(f"  resolved from the pinned mappings: {' '.join(args)}\n")

    classes = work / "classes-redstone"
    classes.mkdir(exist_ok=True)
    subprocess.run(["javac", "-nowarn", "-cp", classpath, "-d", str(classes), str(JAVA_SRC)], check=True)
    run_cp = f"{classpath}:{classes}"
    states_tsv = work / "redstone-states.tsv"
    blocks_tsv = work / "redstone-blocks.tsv"
    proc = subprocess.run(
        ["java", "-Xmx3g", "-cp", run_cp, "dw.RedstoneDump", "states", str(states_tsv), str(blocks_tsv), *args],
        check=True,
        capture_output=True,
        text=True,
        cwd=work,
    )
    counted = re.search(
        r"DUMPED states=(\d+) blocks=(\d+) conductors=(\d+) sources=(\d+) entity-blocks=(\d+)"
        r" entity-blocks-made-none=(\d+)",
        proc.stdout,
    )
    if not counted or any(int(counted.group(i)) == 0 for i in range(1, 6)):
        fail(f"the dumper reported nothing to count: {proc.stdout.strip()!r}")
    sys.stderr.write(f"  dumper: {counted.group(0)}\n")
    per = tops.read_states(states_tsv, 4)
    covered = sum(len(v) for v in per.values())
    if covered != int(counted.group(1)):
        fail(f"read {covered} states, the dumper produced {counted.group(1)}")

    block_chain: dict[str, list[str]] = {}
    entity_chain: dict[str, list[str]] = {}
    made_none: list[str] = []
    for ln in blocks_tsv.read_text(encoding="utf8").splitlines():
        state, bchain, bechain = ln.split("\t")
        m = tops.STATE_RE.match(state)
        if not m:
            fail(f"unparsable blockstate from the dumper: {state!r}")
        if bechain == "!":
            made_none.append(m.group(1))
        block_chain[m.group(1)] = bchain.split(",")
        entity_chain[m.group(1)] = [] if bechain in ("-", "!") else bechain.split(",")
    if set(block_chain) != set(per):
        fail("the per-block and per-state dumps name different blocks")
    with zipfile.ZipFile(inner_jar) as z:
        entries = [n[: -len(".class")].replace("/", ".") for n in z.namelist() if n.endswith(".class")]
    nested = collections.defaultdict(list)
    for e in entries:
        if "$" in e:
            nested[e.split("$", 1)[0]].append(e)
    closure: dict[str, list[str]] = {}
    for block in block_chain:
        full: list[str] = []
        for n in block_chain[block] + entity_chain[block]:
            full.append(n)
            full.extend(sorted(nested.get(n, [])))
        closure[block] = full
    all_classes = sorted({c for v in closure.values() for c in v})
    code = read_bytecode(inner_jar, all_classes, work)
    cls_names, method_names = mapped_names(mappings, maps)
    return Blocks(
        version,
        jar,
        mappings,
        maps,
        inner_jar,
        run_cp,
        covered,
        per,
        block_chain,
        entity_chain,
        made_none,
        closure,
        code,
        cls_names,
        method_names,
    )


def generate(work: pathlib.Path) -> tuple[str, str]:
    bl = boot(work)
    signal_getter = light.resolve(bl.maps, CLASS_SIGNAL_GETTER)[0]
    wanted = signal_methods(bl.mappings, bl.maps)
    sys.stderr.write(f"  SignalGetter {signal_getter}: {sorted(wanted)}\n")
    per = bl.per

    # Per block: the conductor class and the source flag, over every state.
    conductor: dict[str, str] = {}
    source: dict[str, bool] = {}
    for block, states in per.items():
        vals = [tuple(x == "true" for x in v) for _, v in states]
        for c, f, faces, _ in vals:
            if f != faces:
                fail(
                    f"{block}: isCollisionShapeFullBlock ({f}) disagrees with six full faces ({faces}) —"
                    " the engine's reading of `shape` would not be the game's"
                )
        if all(c == f for c, f, _, _ in vals):
            conductor[block] = "shape"
        elif all(c for c, _, _, _ in vals):
            conductor[block] = "always"
        elif not any(c for c, _, _, _ in vals):
            conductor[block] = "never"
        else:
            fail(f"{block}: conducts on some states and neither always, never nor by its shape")
        source[block] = any(s for _, _, _, s in vals)

    # Per method: whether it invokes a SignalGetter read on a SignalGetter.
    all_classes = sorted({c for v in bl.closure.values() for c in v})
    calls = [
        (c, m, r, n, d)
        for c in all_classes
        for m, cs in bl.code[c].methods.items()
        for (op, r, n, d) in cs
        if op != "indy"
    ]
    if not any((n, d) in wanted for (_, _, r, n, d) in calls):
        fail("no class invokes any SignalGetter method — the bytecode read found nothing")
    candidates = sorted({r for (_, _, r, n, d) in calls if (n, d) in wanted})
    is_getter = assignable(bl.run_cp, work, signal_getter, candidates, "redstone")
    reading: dict[str, set[tuple[str, str]]] = collections.defaultdict(set)
    for c, m, r, n, d in calls:
        if (n, d) in wanted and is_getter.get(r, False):
            reading[c].add(m)
    class_reads = {c: bool(reading.get(c)) for c in all_classes}
    reads = {b: any(class_reads[c] for c in cs) for b, cs in bl.closure.items()}

    # The declared reading list, held to the methods the jar has.
    found: dict[tuple[str, str], list[str]] = collections.defaultdict(list)
    for c in sorted(reading):
        for meth in sorted(reading[c]):
            found[bl.name(c, meth)].append(c)
    unclassed = sorted(k for k in found if k not in READINGS)
    stale = sorted(k for k in READINGS if k not in found)
    if unclassed or stale:
        lines = [f"  no entry in READINGS: {c}.{m}" for c, m in unclassed]
        lines += [f"  READINGS names a method that reads no signal: {c}.{m}" for c, m in stale]
        fail(
            f"the declared reading list does not class every reading method"
            f" ({len(unclassed)} unclassed, {len(stale)} stale):\n" + "\n".join(lines)
        )
    for key, (at, _) in READINGS.items():
        bad = set(at) - {"own", "above", "half", "placement"}
        if bad or not at:
            fail(f"READINGS {key[0]}.{key[1]}: unknown position {sorted(bad) or 'none'}")
    above_classes = {c for k, cs in found.items() if "above" in READINGS[k][0] for c in cs}
    reads_above = {b: any(c in above_classes for c in cs) for b, cs in bl.closure.items()}
    for b in reads_above:
        if reads_above[b] and not reads[b]:
            fail(f"{b}: reads above and reads no signal")

    # The declared relay list, held to every source's block class.
    src_class = {b: bl.cls_names.get(bl.block_chain[b][0]) for b in per if source[b]}
    for b, c in src_class.items():
        if c is None:
            fail(f"{b}: the mappings name no class {bl.block_chain[b][0]}")
    classes_src = set(src_class.values())
    unclassed_src = sorted(classes_src - set(RELAYS))
    stale_src = sorted(set(RELAYS) - classes_src)
    if unclassed_src or stale_src:
        lines = [f"  no entry in RELAYS: {c}" for c in unclassed_src]
        lines += [f"  RELAYS names a class no source has: {c}" for c in stale_src]
        fail(
            f"the declared relay list does not class every source"
            f" ({len(unclassed_src)} unclassed, {len(stale_src)} stale):\n" + "\n".join(lines)
        )
    relay: dict[str, str] = {}
    for b in per:
        rest = RELAYS[src_class[b]][0] if source[b] else None
        if rest is not None:
            k, v = rest.split("=", 1)
            if not any(p.get(k) == v for p, _ in per[b]):
                fail(f"{b}: RELAYS says it rests at {rest}, and no state of it has {rest}")
            if not reads[b]:
                fail(f"{b}: a relay that reads no signal")
        relay[b] = rest or "-"

    rows = [
        (f"minecraft:{b}", conductor[b], source[b], reads[b], relay[b], reads_above[b])
        for b in sorted(per)
    ]
    n_reads = sum(1 for r in rows if r[3])
    n_src = sum(1 for r in rows if r[2])
    n_relay = sum(1 for r in rows if r[4] != "-")
    n_above = sum(1 for r in rows if r[5])
    jar_sha = hashlib.sha256(bl.jar.read_bytes()).hexdigest()
    map_sha = hashlib.sha1(bl.mappings.read_bytes()).hexdigest()
    head = [
        f"# Redstone facts of every block of Minecraft Java {bl.version}.",
        "#",
        "# MEASURED, not written (spec-0100 §4.2, spec-0146 §2), one row per block id:",
        "#   conductor     BlockState.isRedstoneConductor(EmptyBlockGetter.INSTANCE, BlockPos.ZERO)",
        "#                 over every state, set against isCollisionShapeFullBlock (the game's",
        "#                 default): `shape` when they agree on every state, else `always`/`never`.",
        "#                 isCollisionShapeFullBlock equals \"all six collision faces full\" on every",
        "#                 state (asserted by the dumper), so `shape` is read from the face table.",
        "#   signal_source BlockState.isSignalSource(), true when any state is one.",
        "#   reads_signal  a method of the block class or an ancestor below BlockBehaviour, of its",
        "#                 block-entity class or an ancestor below BlockEntity, or of a class nested",
        "#                 in any of them, invokes a SignalGetter method (getSignal, getDirectSignal,",
        "#                 getDirectSignalTo, getControlInputSignal, hasSignal, hasNeighborSignal,",
        "#                 getBestNeighborSignal) on a receiver assignable to SignalGetter (javap).",
        "#   relay         for a source that emits only what it receives, the state in which it",
        "#                 emits nothing (`-` for every other block): the dumper's declared RELAYS",
        "#                 list, one entry per source class, each with its read site.",
        "#   reads_above   one of the block's reading methods asks at the cell above it: the",
        "#                 dumper's declared READINGS list, one entry per method that invokes a",
        "#                 SignalGetter read, each with its read site.",
        f"#   server jar sha256 {jar_sha}",
        f"#   server mappings sha1 {map_sha}",
        "# Regenerate with tools/maintenance/dump-redstone.py; --check diffs against this file.",
        "#",
        f"# {len(rows)} blocks over {bl.states} blockstates; {n_src} signal sources; {n_reads} read a signal;",
        f"# {n_relay} relays; {n_above} read above; {len(READINGS)} reading methods declared, over"
        f" {len(RELAYS)} source classes;",
        f"# {len(all_classes)} classes read by javap. EntityBlocks whose newBlockEntity makes none,",
        f"# so only their block classes are read: {', '.join(sorted(bl.made_none)) or 'none'}.",
        "#",
        "# block<TAB>conductor<TAB>signal_source<TAB>reads_signal<TAB>relay<TAB>reads_above",
    ]
    body = "\n".join(
        f"{n}\t{c}\t{str(s).lower()}\t{str(r).lower()}\t{y}\t{str(a).lower()}" for n, c, s, r, y, a in rows
    )
    return bl.version, "\n".join(head) + "\n" + body + "\n"


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--check", action="store_true", help="diff against the committed table")
    ap.add_argument("--work", help="cache directory for the jar and mappings")
    args = ap.parse_args()
    work = (
        pathlib.Path(args.work).resolve()
        if args.work
        else pathlib.Path(tempfile.mkdtemp(prefix="dwredstone-"))
    )
    version, text = generate(work)
    target = DATA_DIR / f"redstone-{version}.tsv"
    if args.check:
        if not target.exists():
            fail(f"{target} does not exist")
        if target.read_text(encoding="utf8") == text:
            print(f"dump-redstone: {target.relative_to(ROOT)} matches the pinned jar")
            return
        sys.exit(f"dump-redstone: {target.relative_to(ROOT)} DISAGREES with the pinned jar")
    target.write_text(text, encoding="utf8")
    print(f"dump-redstone: wrote {target.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
