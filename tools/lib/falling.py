"""Which blocks fall when nothing holds them up — the engine's one answer, read
from the two tables the engine reads it from.

`crates/delvec/src/compiler/assembled.rs::is_falling_block` (what `DW0313` and
the closure of a written falling block read) answers: the block's `self` row of
`crates/dsl/data/block-behaviour-<version>.tsv` holds `falls`, and its row of
`crates/dsl/data/support-<version>.tsv` is `free` — it needs nothing beside it,
so it is a block that falls rather than one that breaks. A Python reader cannot
call the Rust function, so it reads the same two tables by the same rule, and
`tools/tests/test_block_appearance.py` holds the rule to the Rust function's own
source. Every Python tool that asks whether a block falls asks here
(`tools/creator/block-appearance.py`, `tools/ci/check-written-world.py`).
"""

from __future__ import annotations

import functools
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
DATA = REPO / "crates" / "dsl" / "data"
VERSION = "1.21.11"


def _rows(path: Path) -> list[list[str]]:
    return [
        line.split("\t")
        for line in path.read_text(encoding="utf8").splitlines()
        if line and not line.startswith("#")
    ]


@functools.cache
def falling_ids(version: str = VERSION) -> frozenset[str]:
    """Every namespaced block id that falls: `falls` in its `self` row, and a
    support row for the bare id that reads `free`."""
    falls = {
        r[0]
        for r in _rows(DATA / f"block-behaviour-{version}.tsv")
        if "falls" in r[3].split(",")
    }
    free = {r[0] for r in _rows(DATA / f"support-{version}.tsv") if len(r) > 1 and r[1] == "free"}
    out = frozenset(falls & free)
    if not out:
        raise SystemExit(f"falling: no block of {version} falls — the tables were not read")
    return out


def is_falling(name: str) -> bool:
    """Whether the block of `name` (an id or a state, namespaced or bare) falls."""
    bare = name.split("[", 1)[0]
    if ":" not in bare:
        bare = f"minecraft:{bare}"
    return bare in falling_ids()
