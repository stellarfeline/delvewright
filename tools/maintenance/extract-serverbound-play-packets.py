#!/usr/bin/env python3
"""Regenerate `crates/dsl/data/serverbound-play-packets-1.21.11.json` from the
protocol table the harness pins: every packet a 1.21.11 client sends in the play
state.

A play's steps are the inputs a player's client sends (spec-0147 §2.2), and the
pinned game takes a fixed set of them. The set is read here from
`minecraft-data`'s `pc/1.21.11/protocol.json` at the version
`harness/package-lock.json` pins, and never written down by hand; the table in
`docs/reference/authored-content.md` classes each packet once and
`crates/dsl/tests/it/play_inputs.rs` holds it to this list in both directions.

## Two methods

1. **The packet mapper**: `play.toServer.types.packet`, the varint id to name
   mapping the client writes.
2. **The params switch**: the same type's `params` switch, whose field keys are
   the names the codec dispatches a body on. The two name sets must be equal.

    tools/maintenance/extract-serverbound-play-packets.py            # regenerate
    tools/maintenance/extract-serverbound-play-packets.py --check    # non-zero if it would change

Reads `harness/node_modules/minecraft-data` (`npm ci` in `harness/`), and refuses
unless its version is the one `harness/package-lock.json` pins. A maintenance
tool: CI reads the committed list and never runs this. Run it when the harness
pin moves.
"""

from __future__ import annotations

import argparse
import json
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
HARNESS = ROOT / "harness"
OUT_JSON = ROOT / "crates" / "dsl" / "data" / "serverbound-play-packets-1.21.11.json"
PROTOCOL_VERSION = "1.21.11"


def fail(msg: str) -> None:
    sys.exit(f"extract-serverbound-play-packets: {msg}")


def pinned_version() -> str:
    lock = json.loads((HARNESS / "package-lock.json").read_text(encoding="utf8"))
    return lock["packages"]["node_modules/minecraft-data"]["version"]


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--check", action="store_true", help="non-zero if the list would change")
    ap.add_argument("--node-modules", default=str(HARNESS / "node_modules"))
    args = ap.parse_args()

    pin = pinned_version()
    pkg = pathlib.Path(args.node_modules) / "minecraft-data"
    try:
        have = json.loads((pkg / "package.json").read_text(encoding="utf8"))["version"]
    except FileNotFoundError:
        fail(f"{pkg} is not installed — run `npm ci` in harness/")
    if have != pin:
        fail(f"installed minecraft-data is {have}, harness/package-lock.json pins {pin} — refusing")
    protocol = json.loads(
        (pkg / "minecraft-data" / "data" / "pc" / PROTOCOL_VERSION / "protocol.json").read_text(
            encoding="utf8"
        )
    )
    packet = protocol["play"]["toServer"]["types"]["packet"][1]
    mapper = next(f for f in packet if f["name"] == "name")
    switch = next(f for f in packet if f["name"] == "params")
    by_id = set(mapper["type"][1]["mappings"].values())
    by_codec = set(switch["type"][1]["fields"])
    if by_id != by_codec:
        fail(
            f"the id mapper and the params switch disagree: mapper-only {sorted(by_id - by_codec)}, "
            f"switch-only {sorted(by_codec - by_id)}"
        )
    if len(by_id) != len(mapper["type"][1]["mappings"]):
        fail("a packet name is mapped from two ids")
    doc = {
        "minecraft_data": pin,
        "protocol": PROTOCOL_VERSION,
        "packets": sorted(by_id),
    }
    # The canonical form `delvec fmt` writes and `tools/ci/check-json-canonical.py`
    # holds every tracked JSON document to: keys sorted, two-space indent.
    text = json.dumps(doc, indent=2, sort_keys=True, ensure_ascii=False) + "\n"
    if args.check:
        if OUT_JSON.read_text(encoding="utf8") != text:
            fail(f"{OUT_JSON.relative_to(ROOT)} is stale — regenerate it")
        print(f"extract-serverbound-play-packets: up to date ({len(by_id)} packets)")
        return
    OUT_JSON.write_text(text, encoding="utf8")
    print(
        f"extract-serverbound-play-packets: wrote {len(by_id)} packets to "
        f"{OUT_JSON.relative_to(ROOT)} (minecraft-data {pin})"
    )


main()
