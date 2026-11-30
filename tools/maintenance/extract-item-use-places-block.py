#!/usr/bin/env python3
"""Regenerate `crates/dsl/data/item-use-places-block-1.21.11.json` from the PINNED
Minecraft server jar: every item whose use in the air places a block.

An adventure-mode player breaks and places no block by hand, and a use on a block
places nothing for such a player whose stack carries no `can_place_on`, for every
item (`ItemStack.useOn` returns before `Item.useOn`). A use in the air is not
behind that test: `PlaceOnWaterBlockItem` places its block on the water it is
aimed at past it, and the client sends that use after a use on a block or a body
that passes. So a play step that makes a use holding such an item is a player's
write of Space, which `DW1160` refuses (spec-0147 §2.2). Which items those are is
a fact of the pinned game, read from it here and never written down by hand
(`docs/reference/authored-content.md`, *Record: what a step can change in the
world*, holds the reading of the 29 `Item.use` overrides this class came from).

## Two methods

1. **Runtime**: the dumper boots the registries and asks every item whether it is an
   instance of `PlaceOnWaterBlockItem`.
2. **Bytecode**: `javap -v` over `Items`: the items registered through a method
   handle that constructs `PlaceOnWaterBlockItem` (`REF_newInvokeSpecial`), named by
   the field the registration is stored in. The two sets must be equal.

    tools/maintenance/extract-item-use-places-block.py            # regenerate the table
    tools/maintenance/extract-item-use-places-block.py --check    # non-zero if it would change

The jar is identified by `versions.toml` and refused unless its sha256 matches
the pin. The mappings come from piston-meta and are sha1-verified. No obfuscated
name is written down here or in the Java dumper.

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
JAVA_SRC = ROOT / "tools" / "maintenance" / "placeuse" / "PlaceUseDump.java"
OUT_JSON = ROOT / "crates" / "dsl" / "data" / "item-use-places-block-1.21.11.json"
MANIFEST = "https://launchermeta.mojang.com/mc/game/version_manifest_v2.json"

CLASS_SHARED = "net.minecraft.SharedConstants"
CLASS_BOOTSTRAP = "net.minecraft.server.Bootstrap"
CLASS_BUILTIN = "net.minecraft.core.registries.BuiltInRegistries"
CLASS_REGISTRY = "net.minecraft.core.Registry"
CLASS_ITEMS = "net.minecraft.world.item.Items"
CLASS_PLACER = "net.minecraft.world.item.PlaceOnWaterBlockItem"


def fail(msg: str) -> None:
    sys.exit(f"extract-item-use-places-block: {msg}")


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
    """ProGuard mappings -> {deobf class: (obf class, fields, methods)}; a field
    maps its deobf name to its obf name, a method `name(args)` and bare `name`."""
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


def bytecode_items(classpath: str, maps) -> set[str]:
    """Method 2: the items `Items` registers through a method handle that
    constructs the placer class, named by the field that holds the registration."""
    items_obf = maps[CLASS_ITEMS][0]
    placer_obf = maps[CLASS_PLACER][0]
    text = subprocess.run(
        [jdk_tool("javap"), "-p", "-v", "-constants", "-classpath", classpath, items_obf],
        check=True, capture_output=True, text=True,
    ).stdout
    boot = text[text.index("\nBootstrapMethods:"):]
    placing = set()
    for m in re.finditer(
        rf"^\s+(\d+): #\d+ REF_invokeStatic .*\n\s+Method arguments:\n(?:\s+#\d+ .*\n)*?"
        rf"\s+#\d+ REF_newInvokeSpecial {re.escape(placer_obf)}\.",
        boot,
        re.M,
    ):
        placing.add(m.group(1))
    if not placing:
        fail("no bootstrap method constructs the placer class — the bytecode reading found nothing")
    # An `invokedynamic ... InvokeDynamic #N:` in the static initialiser, then the
    # `putstatic` that stores the registered item.
    clinit = text[text.index("static {};"):text.index("\nBootstrapMethods:")]
    fields_obf = {v: k for k, v in maps[CLASS_ITEMS][1].items()}
    found: set[str] = set()
    pending = None
    for line in clinit.splitlines():
        d = re.search(r"invokedynamic .*InvokeDynamic #(\d+):", line)
        if d:
            pending = d.group(1) if d.group(1) in placing else None
            continue
        s = re.search(r"putstatic .*// Field (\w+):", line)
        if s:
            if pending is not None:
                if s.group(1) not in fields_obf:
                    fail(f"field {s.group(1)} has no name in the mappings")
                found.add("minecraft:" + fields_obf[s.group(1)].lower())
            pending = None
    return found


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--check", action="store_true", help="non-zero if the table would change")
    ap.add_argument("--work", help="cache directory for the jar and mappings")
    args = ap.parse_args()

    work = (
        pathlib.Path(args.work).resolve()
        if args.work
        else pathlib.Path(tempfile.mkdtemp(prefix="dwplaceuse-"))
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
    dump_args += resolve(maps, CLASS_BUILTIN, fields=["ITEM"])
    dump_args += resolve(maps, CLASS_REGISTRY, methods=["getKey"])
    dump_args += resolve(maps, CLASS_PLACER)

    classes = work / "placeuse-classes"
    classes.mkdir(exist_ok=True)
    subprocess.run(
        [jdk_tool("javac"), "-nowarn", "-cp", classpath, "-d", str(classes), str(JAVA_SRC)],
        check=True,
    )
    table = work / "placeuse.tsv"
    proc = subprocess.run(
        [jdk_tool("java"), "-Xmx3g", "-cp", f"{classpath}:{classes}", "dw.PlaceUseDump",
         str(table), *dump_args],
        check=True, capture_output=True, text=True, cwd=work,
    )
    counted = re.search(r"DUMPED items=(\d+) placing=(\d+)", proc.stdout)
    if not counted or int(counted.group(1)) == 0:
        fail(f"the dumper reported nothing to count: {proc.stdout.strip()!r}")
    runtime = [ln for ln in table.read_text(encoding="utf8").splitlines() if ln]
    if len(runtime) != int(counted.group(2)):
        fail(f"dumper counted {counted.group(2)} placing items but wrote {len(runtime)} rows")
    if not runtime:
        fail("the runtime method found no item of the placer class — the instrument is vacuous")

    static = bytecode_items(classpath, maps)
    if set(runtime) != static:
        fail(
            f"the two methods disagree: runtime-only {sorted(set(runtime) - static)}, "
            f"bytecode-only {sorted(static - set(runtime))}"
        )
    sys.stderr.write(
        f"  {counted.group(1)} items, {len(runtime)} whose use in the air places a block, the "
        f"runtime and the bytecode agree: {', '.join(runtime)}\n"
    )

    text = json.dumps(sorted(runtime), indent=2, ensure_ascii=False) + "\n"
    if args.check:
        if OUT_JSON.read_text(encoding="utf8") != text:
            fail(f"{OUT_JSON.relative_to(ROOT)} is stale — regenerate it")
        print(f"extract-item-use-places-block: up to date ({len(runtime)} items)")
        return
    OUT_JSON.write_text(text, encoding="utf8")
    print(
        f"extract-item-use-places-block: wrote {len(runtime)} items to "
        f"{OUT_JSON.relative_to(ROOT)} (Minecraft {pin['version']})"
    )


main()
