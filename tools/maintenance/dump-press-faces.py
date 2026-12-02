#!/usr/bin/env python3
"""Regenerate the press-face table from the PINNED Minecraft server jar.

`crates/dsl/data/press-faces-<version>.tsv` is what
`delvewright_dsl::blockshape::press_faces` reads for **which face of a block a
player's use takes effect on** (spec-0150 §2.1, §5): the click question
(`compiler::click`) aims every press the engine exports at a face the table
admits, and `DW1179` refuses a press from whose stance no such face is met first.

The measure: every block whose use hooks (`BlockBehaviour.useWithoutItem`,
`BlockBehaviour.useItemOn`), as the block's class chain declares them, reach a
read of the click's hit — `BlockHitResult.getDirection` or `HitResult.getLocation`
on a receiver assignable to `HitResult` — through methods of the block's own
class set (`dump-redstone.py`'s), every dispatch target and invokedynamic
followed (`dump-block-behaviour.py`'s walk). A call that hands the hit
(`BlockHitResult` in its descriptor) to a method the class set does not hold —
an interface's default method — is counted as a read: the most adverse answer;
a call to a hook's own default in `BlockBehaviour`, which reads no hit (it
returns `TRY_WITH_EMPTY_HAND` or `PASS`), is not.

The reading: `PRESS`, one declared entry per block class (most derived) whose
use takes effect only on some faces or below some height, each a function of a
state's properties with its read site; and `PRESS_NOT_ENTERED`, the classes the
measure finds whose hit chooses what a use does only under a held item the entry
names, and never whether an empty hand's use is taken — they write no row. The
dumper refuses while a found class has no entry, or an entry names a class no
found block has.

One row per state group of a `PRESS` block (the properties its rule reads):
`block[props]<TAB>faces<TAB>below<TAB>states`, `faces` the faces a use takes
effect on in the order d u n s w e, `below` the height in the cell a hit must not
be above (`-` for none). A block the table does not hold takes a use on every
face at every height.

    tools/maintenance/dump-press-faces.py            # rewrite the table
    tools/maintenance/dump-press-faces.py --check    # regenerate and diff
    tools/maintenance/dump-press-faces.py --check --drop <class>   # must refuse

The pin, fetch and mapping steps are `dump-collision-tops.py`'s, the class set
and bytecode `dump-redstone.py`'s, the hooks and the walk
`dump-block-behaviour.py`'s, imported, not copied. No obfuscated name is
written down here.

Requires a JDK (>= the pin's `javaVersion.majorVersion`, `javap` included) on
PATH and network access. A REGENERATION tool: CI reads the committed table and
never runs this.
"""

from __future__ import annotations

import argparse
import hashlib
import importlib.util
import pathlib
import sys
import tempfile
from typing import Callable

ROOT = pathlib.Path(__file__).resolve().parents[2]
DATA_DIR = ROOT / "crates" / "dsl" / "data"

_spec = importlib.util.spec_from_file_location(
    "dump_block_behaviour", ROOT / "tools" / "maintenance" / "dump-block-behaviour.py"
)
bb = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(bb)
dr = bb.dr
light = bb.light

B = "net.minecraft.world.level.block."
CLASS_HIT = "net.minecraft.world.phys.HitResult"
CLASS_BLOCK_HIT = "net.minecraft.world.phys.BlockHitResult"
FACES = ("d", "u", "n", "s", "w", "e")
SIDES = {"north": "n", "south": "s", "west": "w", "east": "e"}
AXIS = {"n": "z", "s": "z", "w": "x", "e": "x"}

# A rule: a state's properties -> (the faces a use takes, the height a hit must
# not be above, or None).
Rule = Callable[[dict[str, str]], "tuple[str, float | None]"]


def _bell(p: dict[str, str]) -> tuple[str, float | None]:
    axis = AXIS[SIDES[p["facing"]]]
    sides = [f for f in ("n", "s", "w", "e")]
    att = p["attachment"]
    if att == "floor":
        got = [f for f in sides if AXIS[f] == axis]
    elif att in ("single_wall", "double_wall"):
        got = [f for f in sides if AXIS[f] != axis]
    elif att == "ceiling":
        got = sides
    else:
        fail(f"bell attachment {att!r} is no case of isProperHit's switch")
    return "".join(f for f in FACES if f in got), 0.8124


def _front(p: dict[str, str]) -> tuple[str, float | None]:
    return SIDES[p["facing"]], None


# Each entry: (the properties the rule reads, the rule, the read site).
PRESS: dict[str, tuple[tuple[str, ...], Rule, str]] = {
    B + "BellBlock": (
        ("attachment", "facing"),
        _bell,
        "BellBlock.useWithoutItem -> onHit(level, state, hit, player, true) -> "
        "isProperHit(state, hit.getDirection(), hit.getLocation().y - pos.getY()): false for a "
        "face of the Y axis or a height above 0.8124f; by ATTACHMENT, FLOOR: the face's axis is "
        "FACING's, SINGLE_WALL and DOUBLE_WALL: it is not, CEILING: any; a hit that is not proper "
        "is InteractionResult.PASS",
    ),
    B + "ChiseledBookShelfBlock": (
        ("facing",),
        _front,
        "ChiseledBookShelfBlock.useWithoutItem and useItemOn -> "
        "SelectableSlotContainer.getHitSlot(hit, state.getValue(FACING)) -> "
        "getRelativeHitCoordinatesForBlockFace: Optional.empty() unless hit.getDirection() is "
        "FACING; an empty slot is InteractionResult.PASS (TRY_WITH_EMPTY_HAND under an item)",
    ),
    B + "ShelfBlock": (
        ("facing",),
        _front,
        "ShelfBlock.useItemOn -> SelectableSlotContainer.getHitSlot(hit, state.getValue(FACING)): "
        "Optional.empty() unless hit.getDirection() is FACING, and then "
        "InteractionResult.TRY_WITH_EMPTY_HAND",
    ),
}

# Found by the measure; the hit decides only under a held item, never whether an
# empty hand's use is taken.
PRESS_NOT_ENTERED: dict[str, str] = {
    B + "NoteBlock": "NoteBlock.useItemOn: an item in #noteblock_top_instruments on the UP face is "
    "TRY_WITH_EMPTY_HAND (the item is used, the note not played); any other use plays",
    B + "RedStoneOreBlock": "RedStoneOreBlock.useItemOn: lights the ore, then, under a BlockItem, "
    "asks a BlockPlaceContext of the hit whether the item places there (TRY_WITH_EMPTY_HAND: "
    "the block is placed); every other use is SUCCESS",
    B + "PumpkinBlock": "PumpkinBlock.useItemOn: only shears read the hit, to carve the face hit "
    "(a face of the Y axis: the player's facing); every other use is the default",
    B + "CandleCakeBlock": "CandleCakeBlock.useItemOn: with an empty hand on a lit cake, a hit above "
    "half the cell (candleHit) puts the candle out instead of a bite; flint and steel and a fire "
    "charge are TRY_WITH_EMPTY_HAND; both outcomes are taken uses",
    B + "CeilingHangingSignBlock": "CeilingHangingSignBlock.useItemOn: a hanging sign item hit on "
    "the underside is placed (shouldTryToChainAnotherHangingSign); every other use edits the sign",
    B + "WallHangingSignBlock": "WallHangingSignBlock.useItemOn: a hanging sign item hit on a face "
    "beside it is placed (shouldTryToChainAnotherHangingSign); every other use edits the sign",
}


def fail(msg: str) -> None:
    sys.exit(f"dump-press-faces: {msg}")


def readers(bl, work: pathlib.Path) -> set[tuple[str, tuple[str, str]]]:
    """Every method of every block class that reads a click's hit."""
    got = dr.methods_of(bl.mappings, bl.maps, CLASS_BLOCK_HIT, ["getDirection"])
    got |= dr.methods_of(bl.mappings, bl.maps, CLASS_HIT, ["getLocation"])
    return bb.callers(bl, work, got, CLASS_HIT, "press-faces")


def hands_on(bl, block: str, hooks: list[tuple[str, str]], hit_desc: str) -> bool:
    """Whether a use hook passes the hit to a method the block's class set does
    not hold (an interface's default method): counted as a read."""
    cset = set(bl.closure[block])
    frontier = []
    for n, d in hooks:
        for k in bl.block_chain[block]:
            if (n, d) in bl.code[k].methods:
                frontier.append((k, n, d))
                break
    seen = set(frontier)
    while frontier:
        k, n, d = frontier.pop()
        for op, r, nn, dd in bl.code[k].methods[(n, d)]:
            if op == "indy" or hit_desc not in dd.split(")")[0]:
                continue
            owner = None
            c: str | None = r if r in cset else None
            while c is not None and c in cset:
                if (nn, dd) in bl.code[c].methods:
                    owner = c
                    break
                c = bl.code[c].super
            if owner is None:
                # The two hooks' defaults in BlockBehaviour read no hit: they
                # return TRY_WITH_EMPTY_HAND and PASS.
                if (nn, dd) in hooks:
                    continue
                return True
            if (owner, nn, dd) not in seen:
                seen.add((owner, nn, dd))
                frontier.append((owner, nn, dd))
    return False


def generate(work: pathlib.Path) -> tuple[str, str]:
    bl = dr.boot(work)
    hooks: list[tuple[str, str]] = []
    for name in ("useWithoutItem", "useItemOn"):
        got = dr.methods_of(bl.mappings, bl.maps, dr.CLASS_BEHAVIOUR, [name])
        if len(got) != 1:
            fail(f"BlockBehaviour.{name} is {len(got)} methods in the mappings, not one")
        hooks.extend(sorted(got))
    hit_desc = "L" + light.resolve(bl.maps, CLASS_BLOCK_HIT)[0].replace(".", "/") + ";"
    wanted = readers(bl, work)
    if not wanted:
        fail("no method of any block class reads a click's hit: the bytecode read found nothing")
    blocks = sorted(bl.block_chain)
    found = [b for b in blocks if bb.reach(bl, hooks, wanted, b) or hands_on(bl, b, hooks, hit_desc)]
    cls_of = {b: bl.cls_names.get(bl.block_chain[b][0]) for b in found}
    for b, c in cls_of.items():
        if c is None:
            fail(f"{b}: the mappings name no class {bl.block_chain[b][0]}")
    found_cls = set(cls_of.values())
    declared = set(PRESS) | set(PRESS_NOT_ENTERED)
    unclassed = sorted(found_cls - declared)
    stale = sorted(declared - found_cls)
    if unclassed or stale:
        lines = [
            f"  no entry in PRESS or PRESS_NOT_ENTERED: {c} ({', '.join(b for b in found if cls_of[b] == c)})"
            for c in unclassed
        ]
        lines += [f"  an entry names a class no found block has: {c}" for c in stale]
        fail(
            f"the declared reading does not class every block whose use reads the hit"
            f" ({len(unclassed)} unclassed, {len(stale)} stale):\n" + "\n".join(lines)
        )
    rows: list[tuple[str, str, str, int]] = []
    for b in found:
        c = cls_of[b]
        if c not in PRESS:
            continue
        props, rule, _ = PRESS[c]
        groups: dict[tuple[str, ...], int] = {}
        for p, _ in bl.per[b]:
            for k in props:
                if k not in p:
                    fail(f"{b}: the rule of {c} reads `{k}`, and its states hold none")
            key = tuple(p[k] for k in props)
            groups[key] = groups.get(key, 0) + 1
        for key in sorted(groups):
            faces, below = rule(dict(zip(props, key)))
            if not faces:
                fail(f"{b}{list(key)}: the rule admits no face")
            state = f"minecraft:{b}[" + ",".join(f"{k}={v}" for k, v in zip(props, key)) + "]"
            rows.append((state, faces, "-" if below is None else f"{below}", groups[key]))
    jar_sha = hashlib.sha256(bl.jar.read_bytes()).hexdigest()
    map_sha = hashlib.sha1(bl.mappings.read_bytes()).hexdigest()
    entered = sorted({cls_of[b] for b in found if cls_of[b] in PRESS})
    head = [
        f"# The faces a player's use of a block takes effect on, Minecraft Java {bl.version}.",
        "#",
        "# MEASURED and READ, not written (spec-0150 §2.1): the measure is every block whose",
        "# use hooks (BlockBehaviour.useWithoutItem, useItemOn), through methods of the block's",
        "# own class set, read the click's hit (BlockHitResult.getDirection, HitResult.getLocation)",
        "# or hand it to a method outside that set; the reading is the dumper's PRESS, one entry",
        "# per block class with its read site, and PRESS_NOT_ENTERED, the classes whose hit",
        "# chooses what a use does only under a held item, which write no row.",
        "#   faces   the faces a use takes effect on, of d u n s w e (down, up, north, south,",
        "#           west, east).",
        "#   below   the height in the cell, from its floor, a hit must not be above; `-` for none.",
        "# A block this table does not hold takes a use on every face at every height.",
        f"#   server jar sha256 {jar_sha}",
        f"#   server mappings sha1 {map_sha}",
        "# Regenerate with tools/maintenance/dump-press-faces.py; --check diffs against this file.",
        "#",
        f"# {len(found)} blocks found over {len(found_cls)} classes; {len(entered)} classes entered"
        f" ({', '.join(c.rsplit('.', 1)[1] for c in entered)}), {len(PRESS_NOT_ENTERED)} not entered"
        f" ({', '.join(c.rsplit('.', 1)[1] for c in sorted(PRESS_NOT_ENTERED))}); {len(rows)} rows.",
        "#",
        "# block[read-properties]<TAB>faces<TAB>below<TAB>states-this-row-stands-for",
    ]
    body = "\n".join(f"{s}\t{f}\t{b}\t{n}" for s, f, b, n in rows)
    return bl.version, "\n".join(head) + "\n" + body + "\n"


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--check", action="store_true", help="diff against the committed table")
    ap.add_argument("--work", help="cache directory for the jar and mappings")
    ap.add_argument(
        "--drop",
        metavar="CLASS",
        help="remove one entry (a mapped class name) before generating: a perturbation, under"
        " which the dumper must refuse naming its blocks",
    )
    args = ap.parse_args()
    if args.drop:
        if PRESS.pop(args.drop, None) is None and PRESS_NOT_ENTERED.pop(args.drop, None) is None:
            fail(f"--drop {args.drop}: no entry names it")
    work = (
        pathlib.Path(args.work).resolve()
        if args.work
        else pathlib.Path(tempfile.mkdtemp(prefix="dwpressfaces-"))
    )
    version, text = generate(work)
    target = DATA_DIR / f"press-faces-{version}.tsv"
    if args.check:
        if not target.exists():
            fail(f"{target} does not exist")
        if target.read_text(encoding="utf8") == text:
            print(f"dump-press-faces: {target.relative_to(ROOT)} matches the pinned jar")
            return
        sys.exit(f"dump-press-faces: {target.relative_to(ROOT)} DISAGREES with the pinned jar")
    target.write_text(text, encoding="utf8")
    print(f"dump-press-faces: wrote {target.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
