#!/usr/bin/env python3
"""Regenerate the block behaviour table from the PINNED Minecraft server jar.

`crates/dsl/data/block-behaviour-<version>.tsv` is what
`delvewright_dsl::blockshape::block_set_by` reads (spec-0146 §6): one row per
block id of the pinned registry, and in it the behaviour classes of ADR-0041
§4.3 that have been measured. One column is measured today:

- `set_by` — the inputs of a player that may set a block of this id, drawn from
  `use` (`BlockBehaviour.useWithoutItem`, `BlockBehaviour.useItemOn`), `touch`
  (`BlockBehaviour.entityInside`, `Block.stepOn`, `Block.fallOn`), `strike`
  (`BlockBehaviour.attack`) and `shot` (`BlockBehaviour.onProjectileHit`); `-`
  for none. An input is in the set when one of its hooks, as the block's class
  or an ancestor below `BlockBehaviour` declares it, reaches a call that sets a
  block (`LevelWriter.setBlock`, `removeBlock`, `destroyBlock` or
  `Level.setBlockAndUpdate`, on a receiver assignable to `LevelWriter`) through
  methods of the block's own classes: the class set `dump-redstone.py` reads.
  A call is followed to every method of that set it can dispatch to (the
  declaration it resolves to, and every override below the receiver's class),
  and an `invokedynamic` to the method handle it binds (a lambda body or a
  method reference).

What the column does not say: which property moves, to what, and whether one
block of the class refuses the input (an iron door refuses a hand). A change of
state made from a class outside the block's own is not seen; the direction of
that miss is that a block is not called an entry.

    tools/maintenance/dump-block-behaviour.py            # rewrite the table
    tools/maintenance/dump-block-behaviour.py --check    # regenerate and diff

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
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[2]
DATA_DIR = ROOT / "crates" / "dsl" / "data"

_spec = importlib.util.spec_from_file_location(
    "dump_redstone", ROOT / "tools" / "maintenance" / "dump-redstone.py"
)
dr = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(dr)
light = dr.light

CLASS_BLOCK = "net.minecraft.world.level.block.Block"
CLASS_LEVEL = "net.minecraft.world.level.Level"
CLASS_LEVEL_WRITER = "net.minecraft.world.level.LevelWriter"

# The four inputs of ADR-0041 §4.6 and the game's hooks for each, by the class
# that declares the hook's default.
INPUTS: tuple[tuple[str, tuple[tuple[str, str], ...]], ...] = (
    ("use", ((dr.CLASS_BEHAVIOUR, "useWithoutItem"), (dr.CLASS_BEHAVIOUR, "useItemOn"))),
    ("touch", ((dr.CLASS_BEHAVIOUR, "entityInside"), (CLASS_BLOCK, "stepOn"), (CLASS_BLOCK, "fallOn"))),
    ("strike", ((dr.CLASS_BEHAVIOUR, "attack"),)),
    ("shot", ((dr.CLASS_BEHAVIOUR, "onProjectileHit"),)),
)
SETTERS: tuple[tuple[str, tuple[str, ...]], ...] = (
    (CLASS_LEVEL_WRITER, ("setBlock", "removeBlock", "destroyBlock")),
    (CLASS_LEVEL, ("setBlockAndUpdate",)),
)

fail = dr.fail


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
    writer = light.resolve(bl.maps, CLASS_LEVEL_WRITER)[0]
    sys.stderr.write(f"  hooks: {hooks}\n  setters: {sorted(setters)}\n")

    all_classes = sorted({c for v in bl.closure.values() for c in v})
    receivers = sorted(
        {r for c in all_classes for cs in bl.code[c].methods.values() for (op, r, n, d) in cs if (n, d) in setters}
    )
    is_writer = dr.assignable(bl.run_cp, work, writer, receivers, "behaviour")
    sets = {
        (c, m)
        for c in all_classes
        for m, cs in bl.code[c].methods.items()
        if any(op != "indy" and (n, d) in setters and is_writer.get(r, False) for (op, r, n, d) in cs)
    }
    if not sets:
        fail("no method of any block class sets a block — the bytecode read found nothing")

    def ancestors(c: str, cset: set[str]) -> list[str]:
        out = []
        k: str | None = c
        while k is not None and k in cset:
            out.append(k)
            k = bl.code[k].super
        return out

    def targets(op: str, recv: str, n: str, d: str, cset: set[str]) -> list[tuple[str, str, str]]:
        if recv not in cset:
            return []
        out = []
        for k in ancestors(recv, cset):
            if (n, d) in bl.code[k].methods:
                out.append((k, n, d))
                break
        if op in ("invokevirtual", "invokeinterface"):
            for k in cset:
                if k != recv and recv in ancestors(k, cset)[1:] and (n, d) in bl.code[k].methods:
                    out.append((k, n, d))
        return out

    rows: list[tuple[str, str]] = []
    per_input = collections.Counter()
    for block in sorted(bl.block_chain):
        cset = set(bl.closure[block])
        chain = bl.block_chain[block]
        got: list[str] = []
        for inp, _ in INPUTS:
            frontier = []
            for n, d in hooks[inp]:
                for k in chain:
                    if (n, d) in bl.code[k].methods:
                        frontier.append((k, n, d))
                        break
            seen = set(frontier)
            hit = False
            while frontier and not hit:
                k, n, d = frontier.pop()
                if (k, (n, d)) in sets:
                    hit = True
                    break
                for op, r, nn, dd in bl.code[k].methods[(n, d)]:
                    for t in targets(op, r, nn, dd, cset):
                        if t not in seen:
                            seen.add(t)
                            frontier.append(t)
            if hit:
                got.append(inp)
                per_input[inp] += 1
        rows.append((f"minecraft:{block}", ",".join(got) or "-"))

    n_entries = sum(1 for _, s in rows if s != "-")
    jar_sha = hashlib.sha256(bl.jar.read_bytes()).hexdigest()
    map_sha = hashlib.sha1(bl.mappings.read_bytes()).hexdigest()
    head = [
        f"# Behaviour classes of every block of Minecraft Java {bl.version}.",
        "#",
        "# MEASURED, not written (spec-0146 §6), one row per block id:",
        "#   set_by  the inputs of a player that may set a block of this id: `use`",
        "#           (BlockBehaviour.useWithoutItem, useItemOn), `touch` (BlockBehaviour.entityInside,",
        "#           Block.stepOn, Block.fallOn), `strike` (BlockBehaviour.attack), `shot`",
        "#           (BlockBehaviour.onProjectileHit); `-` for none. An input is in the set when",
        "#           one of its hooks, as the block's class or an ancestor below BlockBehaviour",
        "#           declares it, reaches LevelWriter.setBlock / removeBlock / destroyBlock or",
        "#           Level.setBlockAndUpdate on a receiver assignable to LevelWriter, through",
        "#           methods of the block's own classes (the class set dump-redstone.py reads),",
        "#           every dispatch target and every invokedynamic method handle followed.",
        f"#   server jar sha256 {jar_sha}",
        f"#   server mappings sha1 {map_sha}",
        "# Regenerate with tools/maintenance/dump-block-behaviour.py; --check diffs against this file.",
        "#",
        f"# {len(rows)} blocks; {n_entries} set by an input of a player; "
        + ", ".join(f"{inp} {per_input[inp]}" for inp, _ in INPUTS)
        + ";",
        f"# {len(sets)} methods over {len(all_classes)} classes set a block.",
        "#",
        "# block<TAB>set_by",
    ]
    body = "\n".join(f"{n}\t{s}" for n, s in rows)
    return bl.version, "\n".join(head) + "\n" + body + "\n"


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--check", action="store_true", help="diff against the committed table")
    ap.add_argument("--work", help="cache directory for the jar and mappings")
    args = ap.parse_args()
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
