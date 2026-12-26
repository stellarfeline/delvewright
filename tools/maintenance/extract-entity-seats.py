#!/usr/bin/env python3
"""Regenerate `crates/dsl/data/entity-seats-1.21.11.json` from the PINNED
Minecraft jars: the entity types whose body sits when its save data says so, and
the save-data key that says it.

`pose: sitting` (spec-0153 §5) is one `data merge entity` of that key. Which
kinds hold it, and which of those are drawn seated by it, are facts about the
game, so they are read from the game and never written down by hand.

## What the game does (1.21.11, read from the bytecode)

- `TamableAnimal` and `Fox` write a boolean `Sitting` in
  `addAdditionalSaveData` and read it back in `readAdditionalSaveData`, where
  it reaches the synched flag a client is sent: `TamableAnimal#setInSittingPose`,
  `Fox#setSitting`.
- A client draws the seat only where the kind's renderer or model asks for that flag. A
  nautilus is a `TamableAnimal` and holds the key; nothing draws it seated.

## The rule, and its two readings

A type is in the table when both hold:

1. **The save data** (server jar): some class on the type's chain names a seat
   key (`KEYS`) in `addAdditionalSaveData` AND in `readAdditionalSaveData`. The
   two methods must name the same classes, or the tool refuses. The classes of
   a type's body come from booting the registries.
2. **The drawing** (client jar): a class of the client's entity renderers or models
   calls the class's seat getter on a receiver that is on the type's chain.

Each type (1) admits and (2) does not is printed. A key-like string naming a
seat that `KEYS` does not list is refused, so a kind that seats by another key
is read before it is left out.

    tools/maintenance/extract-entity-seats.py            # regenerate the table
    tools/maintenance/extract-entity-seats.py --check    # non-zero if it would change

The server jar is identified by `versions.toml` and refused unless its sha256
matches the pin; the client jar and both mappings come from piston-meta and are
sha1-verified. No obfuscated name is written down here or in the Java dumper.

Requires a JDK >= 21 (`JAVA_HOME`, else `java`/`javac`/`javap` on PATH) and
network access. A maintenance tool: CI reads the committed table and never runs
this. Run it when the MC pin moves.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import urllib.request

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "lib"))
from versions import PinError, pin as versions_pin  # noqa: E402

ROOT = pathlib.Path(__file__).resolve().parents[2]
JAVA_SRC = ROOT / "tools" / "maintenance" / "seats" / "SeatDump.java"
OUT_JSON = ROOT / "crates" / "dsl" / "data" / "entity-seats-1.21.11.json"
MANIFEST = "https://launchermeta.mojang.com/mc/game/version_manifest_v2.json"

CLASS_SHARED = "net.minecraft.SharedConstants"
CLASS_BOOTSTRAP = "net.minecraft.server.Bootstrap"
CLASS_BUILTIN = "net.minecraft.core.registries.BuiltInRegistries"
CLASS_REGISTRY = "net.minecraft.core.Registry"
CLASS_ENTITY_TYPE = "net.minecraft.world.entity.EntityType"
CLASS_ENTITY = "net.minecraft.world.entity.Entity"
CLASS_OUTPUT = "net.minecraft.world.level.storage.ValueOutput"
CLASS_INPUT = "net.minecraft.world.level.storage.ValueInput"
# Where the client draws a body: the renderers, and the models they pose (a
# parrot's renderer asks its model for the pose, and the model asks the body).
DRAWING = ("net.minecraft.client.renderer.entity.", "net.minecraft.client.model.")

# The save-data keys that seat a body.
KEYS = ("Sitting",)
# The getter of the synched flag each saving class's key sets, which a renderer
# or a model asks: `<class>: <method>`.
SEAT_GETTERS = {
    "net.minecraft.world.entity.TamableAnimal": "isInSittingPose()",
    "net.minecraft.world.entity.animal.fox.Fox": "isSitting()",
}


def fail(msg: str) -> None:
    sys.exit(f"extract-entity-seats: {msg}")


def jdk_tool(name: str) -> str:
    home = os.environ.get("JAVA_HOME")
    if home:
        return str(pathlib.Path(home) / "bin" / name)
    found = shutil.which(name)
    if not found:
        fail(f"no `{name}` on PATH and no JAVA_HOME")
    return found


def read_pin() -> dict[str, str]:
    out = {}
    for key in ("version", "server_jar_url", "server_jar_sha256"):
        try:
            out[key] = versions_pin("minecraft", key)
        except PinError as e:
            fail(str(e))
    return out


def fetch(url: str, dest: pathlib.Path, sha: str | None, algo: str = "sha256") -> None:
    if not dest.exists():
        sys.stderr.write(f"  fetching {url}\n")
        with urllib.request.urlopen(url) as r, open(dest, "wb") as f:
            shutil.copyfileobj(r, f)
    if sha is not None:
        got = hashlib.new(algo, dest.read_bytes()).hexdigest()
        if got != sha:
            fail(f"{dest.name}: {algo} is {got}, pin says {sha} — refusing")
        sys.stderr.write(f"  {dest.name}: {algo} matches the pin\n")


def parse_mappings(path: pathlib.Path):
    """ProGuard mappings -> {deobf class: (obf class, fields, methods)}, where
    methods maps `name(descriptor-args)` and bare `name` to the obf name.
    Fields and methods are kept apart, and unindented `#` lines are skipped."""
    out: dict[str, tuple[str, dict[str, str], dict[str, str]]] = {}
    fields = methods = None
    for raw in path.read_text(encoding="utf8").splitlines():
        if raw.startswith("#"):
            continue
        if raw[:1] not in (" ", "\t"):
            m = re.match(r"^(\S+) -> (\S+):$", raw)
            fields = methods = None
            if m:
                fields, methods = {}, {}
                out[m.group(1)] = (m.group(2), fields, methods)
            continue
        if fields is None or methods is None:
            continue
        m = re.match(r"^(?:\d+:\d+:)?(\S+) (\w+)(\([^)]*\))? -> (\S+)$", raw.strip())
        if m:
            if m.group(3) is None:
                fields.setdefault(m.group(2), m.group(4))
            else:
                methods.setdefault(m.group(2) + m.group(3), m.group(4))
                methods.setdefault(m.group(2), m.group(4))
    return out


def resolve(maps, cls: str, fields=(), methods=()) -> list[str]:
    if cls not in maps:
        fail(f"mappings have no class {cls} — the pin moved under this tool")
    obf, fs, ms = maps[cls]
    got = [obf]
    for kind, names, table in (("field", fields, fs), ("method", methods, ms)):
        for name in names:
            if name not in table:
                fail(f"mappings have no {kind} {cls}.{name}")
            got.append(table[name])
    return got


def javap(classpath: str, classes: list[str]) -> str:
    proc = subprocess.run(
        [jdk_tool("javap"), "-p", "-c", "-classpath", classpath, *classes],
        check=True, capture_output=True, text=True,
    )
    return proc.stdout


def strings_of(dump: str, obf_method: str, obf_arg: str) -> set[str]:
    """Every string constant in the method `obf_method(obf_arg)` of a javap dump."""
    m = re.search(
        rf"^  \S[^\n]* {re.escape(obf_method)}\({re.escape(obf_arg)}\)[^\n]*;\n    Code:\n(.*?)(?:\n\n|\n\}})",
        dump, re.S | re.M,
    )
    return set(re.findall(r"// String (.*)$", m.group(1), re.M)) if m else set()


def saving_classes(maps, jar: str, classes: set[str]) -> dict[str, str]:
    """Method 1: the classes (obfuscated) that write a seat key, with the key;
    refused unless the same classes read it back."""
    methods = maps[CLASS_ENTITY][2]
    save, load = (
        (methods[f"{name}({arg})"], resolve(maps, arg)[0])
        for name, arg in (
            ("addAdditionalSaveData", CLASS_OUTPUT),
            ("readAdditionalSaveData", CLASS_INPUT),
        )
    )
    writes, reads = {}, {}
    for cls in sorted(classes):
        dump = javap(jar, [cls])
        for table, method in ((writes, save), (reads, load)):
            named = strings_of(dump, *method)
            other = {
                s for s in named
                if re.fullmatch(r"\w+", s) and re.search(r"(?:^|_)(?:sit|seat)|Sit|Seat", s)
            }
            other -= set(KEYS)
            if other:
                fail(f"{cls} names {sorted(other)} in its save data — read it, then list it in KEYS")
            for key in KEYS:
                if key in named:
                    table[cls] = key
    if writes != reads:
        fail(f"written by {writes}, read back by {reads} — the two must agree")
    if not writes:
        fail("no class saves a seat key")
    return writes


def drawn_receivers(cmaps, client_jar: str) -> dict[str, set[str]]:
    """Method 2: for each saving class, the classes (named) a renderer or model
    of the client asks its seat getter of."""
    obf = [o for c, (o, _, _) in cmaps.items() if c.startswith(DRAWING)]
    if not obf:
        fail(f"the client mappings hold no class under {DRAWING}")
    dump = "".join(
        javap(client_jar, obf[i:i + 200]) for i in range(0, len(obf), 200)
    )
    named = {o: c for c, (o, _, _) in cmaps.items()}
    out: dict[str, set[str]] = {}
    for cls, getter in SEAT_GETTERS.items():
        if cls not in cmaps or getter not in cmaps[cls][2]:
            fail(f"the client mappings have no {cls}#{getter}")
        m = cmaps[cls][2][getter]
        got = {
            named[r.replace("/", ".")]
            for r in re.findall(rf"// Method ([\w$/]+)\.{re.escape(m)}:\(\)Z", dump)
            if r.replace("/", ".") in named
        }
        if not got:
            fail(f"no renderer asks {cls}#{getter}")
        out[cls] = got
    sys.stderr.write(f"  client: {len(obf)} renderer and model class(es) read\n")
    return out


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--check", action="store_true", help="non-zero if the table would change")
    ap.add_argument("--work", help="cache directory for the jar and mappings")
    args = ap.parse_args()

    work = (
        pathlib.Path(args.work).resolve()
        if args.work
        else pathlib.Path(tempfile.mkdtemp(prefix="dwseats-"))
    )
    work.mkdir(parents=True, exist_ok=True)

    pin = read_pin()
    jar = work / "server.jar"
    fetch(pin["server_jar_url"], jar, pin["server_jar_sha256"])
    manifest = work / "manifest.json"
    fetch(MANIFEST, manifest, None)
    entries = [
        v for v in json.loads(manifest.read_text(encoding="utf8"))["versions"]
        if v["id"] == pin["version"]
    ]
    if not entries:
        fail(f"piston manifest has no version {pin['version']}")
    vjson = work / "version.json"
    fetch(entries[0]["url"], vjson, entries[0]["sha1"], "sha1")
    downloads = json.loads(vjson.read_text(encoding="utf8"))["downloads"]
    if downloads["server"]["url"] != pin["server_jar_url"]:
        fail("piston's server jar url disagrees with versions.toml — refusing")
    mappings = work / "server.txt"
    fetch(downloads["server_mappings"]["url"], mappings,
          downloads["server_mappings"]["sha1"], "sha1")

    client = work / "client.jar"
    fetch(downloads["client"]["url"], client, downloads["client"]["sha1"], "sha1")
    client_mappings = work / "client.txt"
    fetch(downloads["client_mappings"]["url"], client_mappings,
          downloads["client_mappings"]["sha1"], "sha1")

    bundle = work / "bundle"
    if not bundle.exists():
        subprocess.run(
            ["unzip", "-o", "-q", str(jar), "-d", str(bundle),
             "META-INF/versions/*", "META-INF/libraries/*"],
            check=True,
        )
    inner = list((bundle / "META-INF" / "versions").rglob("*.jar"))
    if len(inner) != 1:
        fail(f"expected one bundled server jar, found {len(inner)}")
    cp = [str(inner[0])] + sorted(str(p) for p in (bundle / "META-INF" / "libraries").rglob("*.jar"))
    classpath = ":".join(cp)

    maps = parse_mappings(mappings)
    dump_args = []
    dump_args += resolve(maps, CLASS_SHARED, methods=["tryDetectVersion()"])
    dump_args += resolve(maps, CLASS_BOOTSTRAP, methods=["bootStrap()"])
    dump_args += resolve(maps, CLASS_BUILTIN, fields=["ENTITY_TYPE"])
    dump_args += resolve(maps, CLASS_REGISTRY, methods=["getKey"])
    dump_args += resolve(maps, CLASS_ENTITY_TYPE)

    classes = work / "classes"
    classes.mkdir(exist_ok=True)
    subprocess.run(
        [jdk_tool("javac"), "-nowarn", "-cp", classpath, "-d", str(classes), str(JAVA_SRC)],
        check=True,
    )
    table = work / "seats.tsv"
    proc = subprocess.run(
        [jdk_tool("java"), "-Xmx3g", "-cp", f"{classpath}:{classes}", "dw.SeatDump",
         str(table), *dump_args],
        check=True, capture_output=True, text=True, cwd=work,
    )
    counted = re.search(r"DUMPED types=(\d+)", proc.stdout)
    if not counted or int(counted.group(1)) == 0:
        fail(f"the dumper reported nothing to count: {proc.stdout.strip()!r}")

    obf_to_deobf = {obf: cls for cls, (obf, _, _) in maps.items()}
    rows = [ln.split("\t") for ln in table.read_text(encoding="utf8").splitlines()]
    if len(rows) != int(counted.group(1)):
        fail(f"dumper counted {counted.group(1)} types but wrote {len(rows)} rows")
    chains = {r[0]: r[1:] for r in rows}
    seats = saving_classes(maps, str(inner[0]), {c for ch in chains.values() for c in ch})
    savers = {obf_to_deobf[c]: key for c, key in seats.items()}
    if set(savers) != set(SEAT_GETTERS):
        fail(
            f"the classes saving a seat key are {sorted(savers)}, this tool names the "
            f"getter of {sorted(SEAT_GETTERS)} — read the new one before regenerating"
        )
    drawn = drawn_receivers(parse_mappings(client_mappings), str(client))

    out: dict[str, str] = {}
    undrawn = []
    for ident, chain in sorted(chains.items()):
        named = [obf_to_deobf.get(c, c) for c in chain]
        for saver in (c for c in named if c in savers):
            if any(c in drawn[saver] for c in named):
                out[ident] = savers[saver]
            else:
                undrawn.append(ident)
    if not out:
        fail("no type is both saved and drawn seated")
    sys.stderr.write(
        f"  {len(out) + len(undrawn)} of {len(rows)} types save a seat; saved and never "
        f"drawn seated: {undrawn}\n"
    )

    text = json.dumps(out, indent=2, sort_keys=True, ensure_ascii=False) + "\n"
    if args.check:
        if not OUT_JSON.exists() or OUT_JSON.read_text(encoding="utf8") != text:
            fail(f"{OUT_JSON.relative_to(ROOT)} is stale — regenerate it")
        print(f"extract-entity-seats: up to date ({len(out)} of {len(rows)} types)")
        return
    OUT_JSON.write_text(text, encoding="utf8")
    print(
        f"extract-entity-seats: wrote {len(out)} of {len(rows)} entity types "
        f"to {OUT_JSON.relative_to(ROOT)} (Minecraft {pin['version']})"
    )


main()
