#!/usr/bin/env python3
"""Regenerate `crates/delvec/data/registries-1.21.11.json` — the pinned
registries the tree reads that no other vendored file holds (spec-0144 §3) —
from the pinned 1.21.11 registries summary.

One file, one extractor: every registry a check reads that the tree does not
already vendor is added to `EXPECTED` here, and the engine answers every
pinned registry through one entry point (`compiler::registry::pinned`), which
reads this file for the names below.

## Source

`registries/data.min.json` of misode/mcmeta at tag `1.21.11-summary`
(commit `c976eb3b2cfcb9f205171527dec46b266afa3ac9`), the same file
`crates/delvec/data/PROVENANCE.md` records. Fetch it once:

    curl -sSL -o registries.min.json \\
      https://raw.githubusercontent.com/misode/mcmeta/c976eb3b2cfcb9f205171527dec46b266afa3ac9/registries/data.min.json

## Transform

For each name in `EXPECTED`, the array the summary holds under it, each id
namespaced `minecraft:` and the list sorted; the count is checked against
`EXPECTED`. Written as `json.dumps(indent=2, sort_keys=True) + "\\n"`, the
canonical form `tools/ci/check-json-canonical.py` holds tracked JSON to.

    python3 tools/maintenance/extract-pinned-registries.py registries.min.json \\
      crates/delvec/data/registries-1.21.11.json
"""

import hashlib
import json
import pathlib
import sys

EXPECTED_SOURCE_SHA256 = "7efb184902cfef62b431bc9826ebcbcde2c23746e5624326ffcf922e15cf28f9"

# Registry name -> the entry count the pinned summary holds. A registry the
# tree already vendors elsewhere (`item`, `block`, `entity_type`,
# `particle_type`, `sound_event`, `damage_type`, `mob_effect`, `enchantment`,
# `tag/entity_type`) is not listed: `compiler::registry::pinned` routes to that
# file, and no registry is vendored twice.
EXPECTED = {
    "advancement": 1584,
    "attribute": 35,
    "data_component_type": 104,
    "enchantment_effect_component_type": 31,
    "enchantment_entity_effect_type": 15,
    "enchantment_location_based_effect_type": 16,
    "loot_condition_type": 19,
    "point_of_interest_type": 21,
    "recipe": 1470,
    "tag/block": 204,
    "tag/enchantment": 22,
    "tag/item": 198,
    "tag/point_of_interest_type": 3,
    "tag/worldgen/biome": 68,
    "tag/worldgen/structure": 20,
    "test_instance": 1,
    "trigger_type": 58,
    "worldgen/biome": 65,
    "worldgen/configured_feature": 224,
    "worldgen/structure": 34,
    "worldgen/template_pool": 188,
}


def main(argv):
    if len(argv) != 3:
        sys.stderr.write("usage: extract-pinned-registries.py <registries data.min.json> <out.json>\n")
        return 2
    raw = pathlib.Path(argv[1]).read_bytes()
    got = hashlib.sha256(raw).hexdigest()
    if got != EXPECTED_SOURCE_SHA256:
        sys.stderr.write(f"source SHA-256 mismatch\n  expected {EXPECTED_SOURCE_SHA256}\n  got      {got}\n")
        return 2
    src = json.loads(raw)
    out = {}
    for name, count in sorted(EXPECTED.items()):
        ids = sorted(f"minecraft:{i}" for i in src[name])
        if len(ids) != count:
            sys.stderr.write(f"{name}: {len(ids)} entries, expected {count}\n")
            return 1
        out[name] = ids
    pathlib.Path(argv[2]).write_text(json.dumps(out, indent=2, sort_keys=True) + "\n")
    sys.stderr.write(
        "wrote " + ", ".join(f"{k} ({len(v)})" for k, v in out.items()) + f" -> {argv[2]}\n"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
