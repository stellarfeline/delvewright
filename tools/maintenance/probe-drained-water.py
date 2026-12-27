#!/usr/bin/env python3
"""Measure, on the PINNED server, what a cell holds after a write clears it of
water: the cases the build's water model answers (`nav::world::water`).

Each case is a trench one cell wide between stone sides, built, left to settle,
cleared by the commands a delve writes (`fill … air`, `setblock … air`, the
same with `strict`), left to settle again, and read cell by cell. `W0` is a
source, `W1`..`W7` flowing water at that level, `W8` falling water, `.` air,
`L` the block that is not water.

    tools/maintenance/probe-drained-water.py --jar SERVER_JAR --work DIR [--java JAVA]

The jar is refused unless its sha256 is the `versions.toml` pin. Requires a JDK
>= 21; `--work` must not exist. Maintenance tool: never run by CI; run it when
the MC pin moves. Exits 1 when the game disagrees with `EXPECT`; the record is
`docs/reference/authored-content.md`.
"""

from __future__ import annotations

import argparse
import hashlib
import importlib.util
import pathlib
import subprocess
import sys
import time

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "lib"))
from versions import pin as versions_pin  # noqa: E402

# The rcon client, and its rule that every reply is read, are the stack probe's.
_spec = importlib.util.spec_from_file_location("stack_probe", HERE / "probe-stack-identity.py")
assert _spec is not None and _spec.loader is not None
stack = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(stack)

Y = 100
W = "minecraft:water"
AIR = "minecraft:air"
LOGGED = "minecraft:oak_slab[type=bottom,waterlogged=true]"
BARE = "minecraft:oak_slab[type=bottom,waterlogged=false]"

# case -> (cells at y=Y along x, clears as (from, to, tail), what stands after).
# A tail is what follows `minecraft:air` in the command; `set` clears cell by cell.
CASES: dict[str, tuple[list[str], list[tuple[int, int, str]], str]] = {
    "a pool cleared whole": ([W] * 9, [(0, 8, "")], ". . . . . . . . ."),
    "a pool cleared whole, cell by cell": ([W] * 9, [(0, 8, "set")], ". . . . . . . . ."),
    "a pool cleared whole, `replace` water": ([W] * 9, [(0, 8, f" replace {W}")],
                                              ". . . . . . . . ."),
    "a pool with one source left at its mouth": ([W] * 10, [(1, 9, "")],
                                                 "W0 W1 W2 W3 W4 W5 W6 W7 . ."),
    "one cell cleared between two sources": ([W] * 9, [(4, 4, "")],
                                             "W0 W0 W0 W0 W0 W0 W0 W0 W0"),
    "a cell beside a waterlogged block": ([LOGGED] + [W] * 9, [(1, 9, "")],
                                          "L W1 W2 W3 W4 W5 W6 W7 . ."),
    "a cell beside the same block dry": ([BARE] + [W] * 9, [(1, 9, "")],
                                         "L . . . . . . . . ."),
    "a flow whose only source goes": ([W] + [AIR] * 8, [(0, 0, "")], ". . . . . . . . ."),
    "`strict`: a pool with one source left": ([W] * 9, [(1, 8, " strict")],
                                              "W0 . . . . . . . ."),
    "`strict`: a flow whose only source goes": ([W] + [AIR] * 8, [(0, 0, " strict")],
                                                ". W1 W2 W3 W4 W5 W6 W7 ."),
}


def read(r, x: int, z: int) -> str:
    def test(block: str) -> bool:
        said = r.cmd(f"execute if block {x} {Y} {z} {block}", "Test passed", "Test failed")
        return said.startswith("Test passed")

    if test(AIR):
        return "."
    for level in range(9):
        if test(f"{W}[level={level}]"):
            return f"W{level}"
    return "L"


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--jar", required=True, type=pathlib.Path)
    ap.add_argument("--work", required=True, type=pathlib.Path)
    ap.add_argument("--java", default="java")
    a = ap.parse_args()

    want = versions_pin("minecraft", "server_jar_sha256")
    got = hashlib.sha256(a.jar.read_bytes()).hexdigest()
    if got != want:
        sys.exit(f"probe: {a.jar} is sha256 {got}, pin is {want}")
    a.work.mkdir(parents=True, exist_ok=False)
    (a.work / "eula.txt").write_text("eula=true\n")
    (a.work / "server.properties").write_text(
        "level-type=minecraft\\:flat\nenable-rcon=true\n"
        f"rcon.port={stack.RCON_PORT}\nrcon.password={stack.RCON_PASS}\nserver-port=25998\n"
        "online-mode=false\ngenerate-structures=false\n"
        "spawn-protection=0\nmax-tick-time=-1\npause-when-empty-seconds=-1\n")
    log = open(a.work / "server.log", "w")
    proc = subprocess.Popen([a.java, "-Xmx2G", "-jar", str(a.jar.resolve()), "nogui"],
                            cwd=a.work, stdout=log, stderr=subprocess.STDOUT, stdin=subprocess.PIPE)
    try:
        for _ in range(240):
            if "Done (" in (a.work / "server.log").read_text():
                break
            if proc.poll() is not None:
                sys.exit("probe: server exited before Done")
            time.sleep(1)
        else:
            sys.exit("probe: server never reported Done")
        r = stack.Rcon(stack.RCON_PORT, stack.RCON_PASS)
        r.cmd("forceload add 0 0 31 47", "Marked ")
        filled = "Successfully filled"
        rows = {name: 2 + 4 * i for i, name in enumerate(CASES)}
        for name, (cells, _, _) in CASES.items():
            z = rows[name]
            r.cmd(f"fill 1 {Y - 1} {z - 1} {len(cells) + 2} {Y} {z + 1} minecraft:stone", filled)
            for x, block in enumerate(cells):
                r.cmd(f"setblock {x + 2} {Y} {z} {block}", "Changed the block")
        time.sleep(8)
        for name, (_, clears, _) in CASES.items():
            z = rows[name]
            for lo, hi, tail in clears:
                if tail == "set":
                    for x in range(lo, hi + 1):
                        r.cmd(f"setblock {x + 2} {Y} {z} {AIR}", "Changed the block")
                else:
                    r.cmd(f"fill {lo + 2} {Y} {z} {hi + 2} {Y} {z} {AIR}{tail}", filled)
        time.sleep(15)
        disagree = 0
        print(f"jar sha256 {got}")
        for name, (cells, _, expect) in CASES.items():
            seen = " ".join(read(r, x + 2, rows[name]) for x in range(len(cells)))
            agrees = seen == expect
            disagree += not agrees
            print(f"{'agrees' if agrees else 'DISAGREES':<10} {name}: {seen}"
                  + ("" if agrees else f" (expected {expect})"))
        print(f"{len(CASES)} case(s) measured, {disagree} disagreement(s)")
        return 1 if disagree else 0
    finally:
        if proc.poll() is None and proc.stdin is not None:
            proc.stdin.write(b"stop\n")
            proc.stdin.flush()
        try:
            proc.wait(timeout=60)
        except subprocess.TimeoutExpired:
            proc.kill()


if __name__ == "__main__":
    sys.exit(main())
