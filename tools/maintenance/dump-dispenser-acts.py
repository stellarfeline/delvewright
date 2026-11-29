#!/usr/bin/env python3
"""Regenerate the dispenser-acts table from the PINNED Minecraft jars.

`crates/dsl/data/dispenser-acts-<version>.tsv` is what `delvewright_dsl::dispense`
reads when a trap declares `effect: {dispense: {item, count}}` (spec-0146 §7):
which items the engine can fire from a dispenser by command, and the numbers of
the shot. One row per item of the pinned item registry:

- `behaviour` — the class the game's dispenser acts with for that item: the
  class of `DispenserBlock.DISPENSER_REGISTRY.get(item)` when the map holds it,
  else of `DispenserBlock.getDefaultDispenseMethod(new ItemStack(item))` (the two
  branches of `DispenserBlock.getDispenseMethod`), reflected after
  `Bootstrap.bootStrap()` by `tools/maintenance/dispenser/DispenserActDump.java`.
- `form` — the entity a `summon` lays for the act, or `-` where no command form
  is read. A form is a READING, entered in `FORMS` below with its read site; the
  dumper asserts each reading against the jar (the item's class, the behaviour,
  the class that builds the projectile, the entity class it builds, the
  dispense config it takes) and refuses to write a table when one disagrees.

The `#@` header lines are the shot's numbers, each read from the jar here, never
typed: the dispense position (`ProjectileItem$DispenseConfig$Builder`'s default
position function: `DispenserBlock.getDispensePosition(source, offset,
new Vec3(0, lift, 0))`), the default power and uncertainty (the builder's
constructor), the level events the dispenser posts on a launch
(`ProjectileDispenseBehavior.playSound`) and on an empty fire
(`DispenserBlock.dispenseFrom`), and what the client plays for each
(`LevelEventHandler.levelEvent` of the pinned CLIENT jar: the sound event, its
source, volume and pitch, and the id `SoundEvents` registers it under).

    tools/maintenance/dump-dispenser-acts.py            # rewrite the table
    tools/maintenance/dump-dispenser-acts.py --check    # regenerate and diff

The pin, fetch, mapping steps are `dump-collision-tops.py`'s own, imported, not
copied; the client jar is fetched against `versions.toml`'s `client_jar_sha256`.
No obfuscated name is written down here or in the Java dumper.

Requires a JDK (>= the pin's `javaVersion.majorVersion`, `javap` included) on PATH
and network access. A REGENERATION tool: CI reads the committed table and never
runs this. Run it when the MC pin moves.
"""

from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import pathlib
import re
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[2]
JAVA_SRC = ROOT / "tools" / "maintenance" / "dispenser" / "DispenserActDump.java"
DATA_DIR = ROOT / "crates" / "dsl" / "data"
VERSIONS_TOML = ROOT / "versions.toml"

_spec = importlib.util.spec_from_file_location(
    "dump_collision_tops", ROOT / "tools" / "maintenance" / "dump-collision-tops.py"
)
tops = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(tops)
light = tops.light
_rspec = importlib.util.spec_from_file_location(
    "dump_redstone", ROOT / "tools" / "maintenance" / "dump-redstone.py"
)
redstone = importlib.util.module_from_spec(_rspec)
_rspec.loader.exec_module(redstone)
fail = redstone.fail

C_REGISTRIES = "net.minecraft.core.registries.BuiltInRegistries"
C_REGISTRY = "net.minecraft.core.Registry"
C_DISPENSER = "net.minecraft.world.level.block.DispenserBlock"
C_STACK = "net.minecraft.world.item.ItemStack"
C_ITEM_LIKE = "net.minecraft.world.level.ItemLike"
C_ITEM = "net.minecraft.world.item.Item"
C_PROJ_BEHAVIOUR = "net.minecraft.core.dispenser.ProjectileDispenseBehavior"
C_PROJ_ITEM = "net.minecraft.world.item.ProjectileItem"
C_BUILDER = "net.minecraft.world.item.ProjectileItem$DispenseConfig$Builder"
C_ARROW_PICKUP = "net.minecraft.world.entity.projectile.arrow.AbstractArrow$Pickup"
C_LEVEL_EVENTS = "net.minecraft.client.renderer.LevelEventHandler"
C_SOUND_EVENTS = "net.minecraft.sounds.SoundEvents"
C_SOUND_SOURCE = "net.minecraft.sounds.SoundSource"

# The command forms, each a reading with its read site. An item gains a form by
# an entry here; the dumper checks every field against the jar.
#   item          the registry id
#   item_class    the class the registry's item is an instance of
#   builds_in     the class of the item's chain that declares `asProjectile`
#   entity_class  the class `asProjectile` constructs
#   entity        the id `summon` takes [unsupported here: asserted by the PackTest
#                 of spec-0146 §7, which counts entities of this type at the mouth]
#   pickup        the `AbstractArrow$Pickup` constant `asProjectile` stores
#   read          the read site, as the table prints it
FORMS = [
    {
        "item": "minecraft:arrow",
        "item_class": "net.minecraft.world.item.ArrowItem",
        "builds_in": "net.minecraft.world.item.ArrowItem",
        "entity_class": "net.minecraft.world.entity.projectile.arrow.Arrow",
        "entity": "minecraft:arrow",
        "pickup": "ALLOWED",
        "read": "ArrowItem.asProjectile",
    },
    {
        "item": "minecraft:tipped_arrow",
        "item_class": "net.minecraft.world.item.TippedArrowItem",
        "builds_in": "net.minecraft.world.item.ArrowItem",
        "entity_class": "net.minecraft.world.entity.projectile.arrow.Arrow",
        "entity": "minecraft:arrow",
        "pickup": "ALLOWED",
        "read": "TippedArrowItem extends ArrowItem; ArrowItem.asProjectile",
    },
    {
        "item": "minecraft:spectral_arrow",
        "item_class": "net.minecraft.world.item.SpectralArrowItem",
        "builds_in": "net.minecraft.world.item.SpectralArrowItem",
        "entity_class": "net.minecraft.world.entity.projectile.arrow.SpectralArrow",
        "entity": "minecraft:spectral_arrow",
        "pickup": "ALLOWED",
        "read": "SpectralArrowItem.asProjectile",
    },
]

FLOAT_RE = re.compile(r"\bldc(?:_w)?\s+#\d+\s+//\s+float\s+([-\d.E]+)f")
DOUBLE_RE = re.compile(r"\bldc2_w\s+#\d+\s+//\s+double\s+([-\d.E]+)d")
INSN_RE = re.compile(r"^\s*(\d+):\s+(\w+)(.*)$")


def read_client_pin() -> tuple[str, str]:
    body = VERSIONS_TOML.read_text(encoding="utf8").split("[minecraft]", 1)[1].split("\n[", 1)[0]
    out = []
    for key in ("client_jar_url", "client_jar_sha256"):
        m = re.search(rf'^{key}\s*=\s*"([^"]+)"', body, re.M)
        if not m:
            fail(f"versions.toml [minecraft] has no {key}")
        out.append(m.group(1))
    return out[0], out[1]


def signatures(mappings: pathlib.Path, cls: str, classes: dict[str, str]) -> list[tuple[str, str, str]]:
    """Every method of `cls` in the mappings as (mapped name, obfuscated name,
    the header `javap` prints for it with the jar's own type names)."""
    out = []
    inside = False
    for raw in mappings.read_text(encoding="utf8").splitlines():
        if raw.startswith("#"):
            continue
        if raw[:1] not in (" ", "\t"):
            inside = raw.startswith(cls + " -> ")
            continue
        if not inside:
            continue
        m = redstone.MAPPED_METHOD_RE.match(raw.strip())
        if not m:
            continue
        ret, name, params, obf = m.groups()
        jt = lambda t: classes.get(t.replace("[]", ""), t.replace("[]", "")) + "[]" * t.count("[]")  # noqa: E731
        ps = ", ".join(jt(p) for p in params.split(",") if p)
        out.append((name, obf, f"{jt(ret)} {obf}({ps})"))
    return out


def javap(jar: str, cls: str, work: pathlib.Path) -> str:
    return subprocess.run(
        ["javap", "-c", "-p", "-cp", jar, cls], check=True, capture_output=True, text=True, cwd=work
    ).stdout


def body(text: str, header: str) -> list[str]:
    """The instruction lines of the one method whose `javap` header ends with
    `header` (`<ret> <name>(<params>)`)."""
    lines = text.splitlines()
    hits = [i for i, ln in enumerate(lines) if ln.rstrip().endswith(header + ";") and ln.startswith("  ") and not ln.startswith("   ")]
    if len(hits) != 1:
        fail(f"javap: {len(hits)} method(s) with header {header!r}")
    out = []
    for ln in lines[hits[0] + 1 :]:
        if not ln.strip():
            break
        out.append(ln)
    return out


def method(sigs, mapped: str, cls: str) -> tuple[str, str]:
    got = [(o, h) for n, o, h in sigs if n == mapped]
    if len(got) != 1:
        fail(f"mappings: {len(got)} method(s) {cls}.{mapped}")
    return got[0]


def field_names(maps, cls: str) -> dict[str, str]:
    """obfuscated field -> mapped field, of one class."""
    return {o: n for n, o in maps[cls][1].items()}


def read_shot(inner_jar: str, mappings: pathlib.Path, maps, work: pathlib.Path) -> dict[str, str]:
    classes = {k: v[0] for k, v in maps.items()}
    out: dict[str, str] = {}

    # The builder's defaults: each float constant stored into a field.
    builder = maps[C_BUILDER][0]
    text = javap(inner_jar, builder, work)
    sigs = signatures(mappings, C_BUILDER, classes)
    ctor = body(text, f"public {builder}()")
    fields = field_names(maps, C_BUILDER)
    pending = None
    stored: dict[str, str] = {}
    for ln in ctor:
        f = FLOAT_RE.search(ln)
        if f:
            pending = f.group(1)
            continue
        p = re.search(r"putfield\s+#\d+\s+//\s+Field (\w+):F", ln)
        if p and pending is not None:
            stored[fields[p.group(1)]] = pending
            pending = None
    for key in ("power", "uncertainty"):
        if key not in stored:
            fail(f"{C_BUILDER}.<init> stores no float constant into `{key}`: {stored}")
        out[key] = stored[key]

    # The builder's default position function.
    _, head = method(sigs, "lambda$new$0", C_BUILDER)
    lam = body(text, head)
    nums = []
    for ln in lam:
        d = DOUBLE_RE.search(ln)
        if d:
            nums.append(d.group(1))
        elif re.search(r"\bdconst_0\b", ln):
            nums.append("0.0")
        elif re.search(r"\bdconst_1\b", ln):
            nums.append("1.0")
    disp_sigs = signatures(mappings, C_DISPENSER, classes)
    pos_obf = [o for n, o, h in disp_sigs if n == "getDispensePosition" and "double" in h]
    if len(pos_obf) != 1:
        fail(f"{C_DISPENSER}.getDispensePosition(BlockSource,double,Vec3): {len(pos_obf)} found")
    calls = any(f"Method {classes[C_DISPENSER]}.{pos_obf[0]}:" in ln for ln in lam)
    if len(nums) != 4 or not calls or nums[1] != "0.0" or nums[3] != "0.0":
        fail(
            f"{C_BUILDER}.lambda$new$0 is not getDispensePosition(source, d, new Vec3(0, y, 0)): {nums}, calls={calls}"
        )
    out["offset"], out["lift"] = nums[0], nums[2]

    # The launch event: ProjectileDispenseBehavior.playSound posts
    # overrideDispenseEvent().orElse(N).
    pb = maps[C_PROJ_BEHAVIOUR][0]
    _, head = method(signatures(mappings, C_PROJ_BEHAVIOUR, classes), "playSound", C_PROJ_BEHAVIOUR)
    ev = [re.search(r"sipush\s+(\d+)", ln) for ln in body(javap(inner_jar, pb, work), head)]
    ev = [m.group(1) for m in ev if m]
    if len(ev) != 1:
        fail(f"{C_PROJ_BEHAVIOUR}.playSound posts {ev}, not one event")
    out["launch_event"] = ev[0]
    # The builder starts with no override (`OptionalInt.empty()`).
    if not any("java/util/OptionalInt.empty" in ln for ln in ctor):
        fail(f"{C_BUILDER}.<init> does not start overrideDispenseEvent empty")

    # The empty fire: DispenserBlock.dispenseFrom posts N when no slot is found.
    _, head = method(disp_sigs, "dispenseFrom", C_DISPENSER)
    ev = [re.search(r"sipush\s+(\d+)", ln) for ln in body(javap(inner_jar, classes[C_DISPENSER], work), head)]
    ev = [m.group(1) for m in ev if m]
    if len(ev) != 1:
        fail(f"{C_DISPENSER}.dispenseFrom posts {ev}, not one event")
    out["fail_event"] = ev[0]
    return out


def read_client_sounds(work: pathlib.Path, events: list[str]) -> dict[str, tuple[str, str, str, str]]:
    """What the pinned client plays for each level event: (sound id, source
    name, volume, pitch), read from `LevelEventHandler.levelEvent`."""
    url, sha = read_client_pin()
    jar = work / "client.jar"
    light.fetch(url, jar, sha)
    vjson = json.loads((work / "version.json").read_text(encoding="utf8"))
    cm = vjson["downloads"]["client_mappings"]
    mappings = work / "client.txt"
    light.fetch(cm["url"], mappings, cm["sha1"], "sha1")
    maps = light.parse_mappings(mappings)
    classes = {k: v[0] for k, v in maps.items()}
    handler = maps[C_LEVEL_EVENTS][0]
    _, head = method(signatures(mappings, C_LEVEL_EVENTS, classes), "levelEvent", C_LEVEL_EVENTS)
    insns = body(javap(str(jar), handler, work), head)
    targets: dict[str, int] = {}
    for ln in insns:
        m = re.match(r"^\s+(\d+): (\d+)$", ln)
        if m:
            targets.setdefault(m.group(1), int(m.group(2)))
    sound_ev = maps[C_SOUND_EVENTS][0]
    sound_src = maps[C_SOUND_SOURCE][0]
    ev_fields = field_names(maps, C_SOUND_EVENTS)
    src_fields = field_names(maps, C_SOUND_SOURCE)
    # What each SoundEvents field registers as, and each SoundSource's name.
    ev_text = javap(str(jar), sound_ev, work)
    ev_ids: dict[str, str] = {}
    last = None
    for ln in body(ev_text, "static {}"):
        s = re.search(r"//\s+String (\S+)$", ln)
        if s:
            last = s.group(1)
        p = re.search(rf"putstatic\s+#\d+\s+//\s+Field (\w+):L{re.escape(classes['net.minecraft.sounds.SoundEvent'])};", ln)
        if p and last is not None:
            ev_ids[ev_fields[p.group(1)]] = last
            last = None
    src_names: dict[str, str] = {}
    strings: list[str] = []
    for ln in body(javap(str(jar), sound_src, work), "static {}"):
        s = re.search(r"//\s+String (\S+)$", ln)
        if s:
            strings.append(s.group(1))
        p = re.search(rf"putstatic\s+#\d+\s+//\s+Field (\w+):L{re.escape(sound_src)};", ln)
        if p:
            if len(strings) != 2:
                fail(f"SoundSource constant {p.group(1)} built from {strings}")
            src_names[src_fields[p.group(1)]] = strings[1]
            strings = []
    out = {}
    for e in events:
        if e not in targets:
            fail(f"LevelEventHandler.levelEvent has no case {e}")
        at = [i for i, ln in enumerate(insns) if (m := INSN_RE.match(ln)) and int(m.group(1)) == targets[e]]
        if len(at) != 1:
            fail(f"LevelEventHandler.levelEvent: case {e} jumps to no instruction")
        sound = source = None
        floats: list[str] = []
        for ln in insns[at[0] :]:
            g = re.search(r"getstatic\s+#\d+\s+//\s+Field (\w+)\.(\w+):", ln)
            if g and g.group(1) == sound_ev and sound is None:
                sound = ev_fields[g.group(2)]
            elif g and g.group(1) == sound_src and source is None:
                source = src_fields[g.group(2)]
            elif sound and source:
                c = re.search(r"\bfconst_(\d)\b", ln)
                f = FLOAT_RE.search(ln)
                if c:
                    floats.append(f"{c.group(1)}.0")
                elif f:
                    floats.append(f.group(1))
            if re.search(r"\bgoto\b", ln):
                break
        if sound is None or source is None or len(floats) != 2:
            fail(f"LevelEventHandler.levelEvent case {e}: sound={sound} source={source} floats={floats}")
        out[e] = (f"minecraft:{ev_ids[sound]}", src_names[source], floats[0], floats[1])
        sys.stderr.write(f"  level event {e}: SoundEvents.{sound} SoundSource.{source} {floats}\n")
    return out


def check_forms(rows, inner_jar: str, mappings: pathlib.Path, maps, work: pathlib.Path) -> None:
    classes = {k: v[0] for k, v in maps.items()}
    back, _ = redstone.mapped_names(mappings, maps)
    for f in FORMS:
        if f["item"] not in rows:
            fail(f"form for {f['item']}: no such item")
        chain, behaviour, _ = rows[f["item"]]
        if chain[0] != f["item_class"]:
            fail(f"{f['item']}: is a {chain[0]}, the reading says {f['item_class']}")
        if behaviour != C_PROJ_BEHAVIOUR:
            fail(f"{f['item']}: the dispenser acts with {behaviour}, not {C_PROJ_BEHAVIOUR}")
        declares = [c for c in chain if "asProjectile" in maps.get(c, ("", {}, {}))[2]]
        if not declares or declares[0] != f["builds_in"]:
            fail(f"{f['item']}: asProjectile is declared in {declares}, the reading says {f['builds_in']}")
        if any("createDispenseConfig" in maps.get(c, ("", {}, {}))[2] for c in chain):
            fail(f"{f['item']}: its chain overrides createDispenseConfig; the default shot is not its shot")
        _, head = method(signatures(mappings, f["builds_in"], classes), "asProjectile", f["builds_in"])
        insns = body(javap(inner_jar, classes[f["builds_in"]], work), head)
        made = [back.get(m.group(1), m.group(1)) for ln in insns if (m := re.search(r"\bnew\s+#\d+\s+//\s+class (\S+)$", ln))]
        if made != [f["entity_class"]]:
            fail(f"{f['item']}: asProjectile constructs {made}, the reading says {f['entity_class']}")
        pick = field_names(maps, C_ARROW_PICKUP)
        got = [pick.get(m.group(2)) for ln in insns if (m := re.search(r"getstatic\s+#\d+\s+//\s+Field (\S+)\.(\w+):", ln)) and m.group(1) == classes[C_ARROW_PICKUP]]
        if got != [f["pickup"]]:
            fail(f"{f['item']}: asProjectile stores pickup {got}, the reading says {f['pickup']}")
        sys.stderr.write(f"  form {f['item']}: {f['item_class']} -> {f['entity_class']} (pickup {f['pickup']})\n")


def generate(work: pathlib.Path) -> tuple[str, str]:
    version, jar, mappings, classpath, maps = tops.prepare(work)
    inner_jar = classpath.split(":")[0]
    back, _ = redstone.mapped_names(mappings, maps)
    args = []
    args += light.resolve(maps, tops.CLASS_SHARED, methods=["tryDetectVersion"])
    args += light.resolve(maps, tops.CLASS_BOOTSTRAP, methods=["bootStrap"])
    args += light.resolve(maps, C_REGISTRIES, fields=["ITEM"])
    args += light.resolve(maps, C_REGISTRY, methods=["getKey"])
    args += light.resolve(maps, C_DISPENSER, fields=["DISPENSER_REGISTRY"], methods=["getDefaultDispenseMethod"])
    args += light.resolve(maps, C_STACK)
    args += light.resolve(maps, C_ITEM_LIKE)
    args += light.resolve(maps, C_ITEM)
    sys.stderr.write(f"  resolved from the pinned mappings: {' '.join(args)}\n")

    out_classes = work / "classes-dispenser"
    out_classes.mkdir(exist_ok=True)
    subprocess.run(["javac", "-nowarn", "-cp", classpath, "-d", str(out_classes), str(JAVA_SRC)], check=True)
    dump = work / "dispenser-items.tsv"
    proc = subprocess.run(
        ["java", "-Xmx3g", "-cp", f"{classpath}:{out_classes}", "dw.DispenserActDump", str(dump), *args],
        check=True,
        capture_output=True,
        text=True,
        cwd=work,
    )
    counted = re.search(r"DUMPED items=(\d+) registry=(\d+) default=(\d+) map-size=(\d+)", proc.stdout)
    if not counted or any(int(counted.group(i)) == 0 for i in range(1, 5)):
        fail(f"the dumper reported nothing to count: {proc.stdout.strip()!r}")
    sys.stderr.write(f"  dumper: {counted.group(0)}\n")

    def mapped(name: str) -> str:
        if name.endswith("$$Lambda"):
            host = name[: -len("$$Lambda")]
            return back.get(host, host) + "$$Lambda"
        if name not in back:
            fail(f"class {name} is in no mapping")
        return back[name]

    rows: dict[str, tuple[list[str], str, str]] = {}
    for ln in dump.read_text(encoding="utf8").splitlines():
        item, chain, behaviour, source = ln.split("\t")
        rows[item] = ([mapped(c) for c in chain.split(",")], mapped(behaviour), source)
    if len(rows) != int(counted.group(1)):
        fail(f"read {len(rows)} rows, the dumper wrote {counted.group(1)}")

    check_forms(rows, inner_jar, mappings, maps, work)
    shot = read_shot(inner_jar, mappings, maps, work)
    sounds = read_client_sounds(work, [shot["launch_event"], shot["fail_event"]])
    form = {f["item"]: f for f in FORMS}

    n_proj = sum(1 for _, b, _ in rows.values() if b == C_PROJ_BEHAVIOUR)
    n_reg = sum(1 for _, _, s in rows.values() if s == "registry")
    jar_sha = hashlib.sha256(jar.read_bytes()).hexdigest()
    map_sha = hashlib.sha1(mappings.read_bytes()).hexdigest()
    client_sha = hashlib.sha256((work / "client.jar").read_bytes()).hexdigest()
    cmap_sha = hashlib.sha1((work / "client.txt").read_bytes()).hexdigest()
    launch = sounds[shot["launch_event"]]
    fail = sounds[shot["fail_event"]]
    head = [
        f"# What the dispenser does with every item of Minecraft Java {version} (spec-0146 §7).",
        "#",
        "# MEASURED, not written, one row per item id of the pinned item registry:",
        "#   behaviour  the class of DispenserBlock.DISPENSER_REGISTRY.get(item) when the map holds",
        "#              the item, else of DispenserBlock.getDefaultDispenseMethod(new ItemStack(item))",
        "#              (the two branches of DispenserBlock.getDispenseMethod), after Bootstrap.bootStrap().",
        "#   form       the entity `summon` lays for the act, or `-`: a reading in the dumper's FORMS",
        "#              list, each asserted against the jar (the item's class, the behaviour, the class",
        "#              declaring asProjectile and the entity class it constructs, the pickup it stores,",
        "#              and no override of createDispenseConfig in the item's chain).",
        "#   read       the read site of the form, or `-`.",
        "#",
        "# The shot (`#@` lines), each read from the jar:",
        "#   offset, lift   ProjectileItem$DispenseConfig$Builder's default position function:",
        "#                  DispenserBlock.getDispensePosition(source, offset, new Vec3(0, lift, 0)),",
        "#                  i.e. the dispenser's centre + offset * facing + (0, lift, 0).",
        "#   power, uncertainty   the builder's constructor defaults (floats), which",
        "#                  ProjectileDispenseBehavior.execute passes to Projectile.shoot along the facing.",
        "#   launch, fail   the level event ProjectileDispenseBehavior.playSound / DispenserBlock.dispenseFrom",
        "#                  posts, and what the pinned client's LevelEventHandler.levelEvent plays for it:",
        "#                  the sound id, the source, the volume and the pitch.",
        f"#   server jar sha256 {jar_sha}",
        f"#   server mappings sha1 {map_sha}",
        f"#   client jar sha256 {client_sha}",
        f"#   client mappings sha1 {cmap_sha}",
        "# Regenerate with tools/maintenance/dump-dispenser-acts.py; --check diffs against this file.",
        "#",
        f"# {len(rows)} items; {n_reg} held by DISPENSER_REGISTRY; {n_proj} dispensed as a projectile;",
        f"# {len(FORMS)} carry a command form.",
        "#",
        f"#@ offset {shot['offset']}",
        f"#@ lift {shot['lift']}",
        f"#@ power {shot['power']}",
        f"#@ uncertainty {shot['uncertainty']}",
        f"#@ launch {shot['launch_event']} {' '.join(launch)}",
        f"#@ fail {shot['fail_event']} {' '.join(fail)}",
        "#",
        "# item<TAB>behaviour<TAB>form<TAB>read",
    ]
    body_rows = []
    for item in sorted(rows):
        _, behaviour, _ = rows[item]
        f = form.get(item)
        body_rows.append(f"{item}\t{behaviour}\t{f['entity'] if f else '-'}\t{f['read'] if f else '-'}")
    return version, "\n".join(head) + "\n" + "\n".join(body_rows) + "\n"


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--check", action="store_true", help="diff against the committed table")
    ap.add_argument("--work", help="cache directory for the jars and mappings")
    args = ap.parse_args()
    work = (
        pathlib.Path(args.work).resolve()
        if args.work
        else pathlib.Path(tempfile.mkdtemp(prefix="dwdispenser-"))
    )
    version, text = generate(work)
    target = DATA_DIR / f"dispenser-acts-{version}.tsv"
    if args.check:
        if not target.exists():
            fail(f"{target} does not exist")
        if target.read_text(encoding="utf8") == text:
            print(f"dump-dispenser-acts: {target.relative_to(ROOT)} matches the pinned jars")
            return
        sys.exit(f"dump-dispenser-acts: {target.relative_to(ROOT)} DISAGREES with the pinned jars")
    target.write_text(text, encoding="utf8")
    print(f"dump-dispenser-acts: wrote {target.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
