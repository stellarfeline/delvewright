#!/usr/bin/env python3
"""Read, from the pinned 1.21.11 server jar, every method that reads each item
data component — the read site an `item-components-1.21.11.tsv` row rests on
(spec-0144 §7, U5).

A component's class in the table says what a stack carrying it can change. What
it can change is what the game does with it, and the game does something with a
component only where its code reads the component's `DataComponents` field. So
the instrument lists, per component of the pinned `data_component_type`
registry, every method of the server jar whose bytecode loads that field
(`getstatic DataComponents.<FIELD>`), named through the pinned server mappings.
It decompiles nothing and runs nothing: it reads `javap -c -p` output.

Usage:

    python3 tools/maintenance/read-component-readers.py <server.jar> <server.txt> \
        <registries data.min.json> <work dir> > readers.tsv

- `<server.jar>`: the jar `versions.toml` pins (`server_jar_sha256`); refused
  on any other sha256.
- `<server.txt>`: the server mappings piston-meta publishes for 1.21.11
  (sha1 `5621e9253f05fd57872bbe7f8ddf5f9a7d525955`); refused on any other sha1.
- `<registries data.min.json>`: misode/mcmeta `1.21.11-summary` registries
  (sha256 pinned in `crates/delvec/data/PROVENANCE.md`); refused otherwise.
- `<work dir>`: where the bundled inner jar is unpacked; created if absent.

Output: `component<TAB>class<TAB>method` rows, sorted, one per (component,
reading method), then a `# summary` line with the component count, the count
with at least one reader, and the javap class count. Exit 1 when a registry
entry has no `DataComponents` field, or javap fails.
"""

import hashlib
import json
import pathlib
import re
import subprocess
import sys
import zipfile

SERVER_SHA256 = "f83b8e093865806f931c7e34aae41b177d4c076335263dd124c75d6d65dd1726"
MAPPINGS_SHA1 = "5621e9253f05fd57872bbe7f8ddf5f9a7d525955"
REGISTRIES_SHA256 = "7efb184902cfef62b431bc9826ebcbcde2c23746e5624326ffcf922e15cf28f9"
COMPONENTS = "net.minecraft.core.component.DataComponents"
BATCH = 400


def digest(path, algo):
    h = hashlib.new(algo)
    h.update(pathlib.Path(path).read_bytes())
    return h.hexdigest()


def parse_mappings(text):
    """ProGuard mappings -> (obf class -> deobf class, deobf class -> {field:
    obf field}, deobf class -> [(obf method, deobf method, deobf arg types)])."""
    classes = {}
    fields = {}
    methods = {}
    cur = None
    for line in text.splitlines():
        if not line or line.startswith("#"):
            continue
        if not line.startswith(" "):
            m = re.match(r"^(\S+) -> (\S+):$", line)
            if m:
                cur = m.group(1)
                classes[m.group(2)] = cur
                fields[cur] = {}
            continue
        body = line.strip()
        if body.startswith("#"):
            continue
        m = re.match(r"^(?:\d+:\d+:)?(\S+) (\S+)\((.*)\)(?::\d+:\d+)? -> (\S+)$", body)
        if m:
            args = [a for a in m.group(3).split(",") if a]
            methods.setdefault(cur, []).append((m.group(4), m.group(2), args))
            continue
        m = re.match(r"^(\S+) (\S+) -> (\S+)$", body)
        if m:
            fields[cur][m.group(2)] = m.group(3)
    return classes, fields, methods


def strip_generics(text):
    """`java.util.List<xq>, int` -> `java.util.List, int`: javap prints type
    arguments, the mappings' descriptors carry none."""
    out, depth = [], 0
    for ch in text:
        if ch == "<":
            depth += 1
        elif ch == ">":
            depth -= 1
        elif depth == 0:
            out.append(ch)
    return "".join(out)


def field_readers(inner, mappings_text, owner, labels):
    """Every method of the unpacked server jar `inner` whose bytecode loads a
    static field of the class `owner` (a Mojang name) that `labels` names
    (Mojang field name -> label): `({(label, class, method)}, classes read)`,
    named through the mappings `mappings_text`. Raises `RuntimeError` when
    javap fails or a labelled field is not in the mappings."""
    classes, fields, methods = parse_mappings(mappings_text)
    obf_of = {v: k for k, v in classes.items()}
    owner_obf = obf_of[owner]
    field_of = {}
    for name, label in labels.items():
        f = fields[owner].get(name)
        if f is None:
            raise RuntimeError(f"no {owner} field {name}")
        field_of[f] = label

    def obf_type(t):
        dims = t.count("[]")
        base = t.replace("[]", "")
        return obf_of.get(base, base) + "[]" * dims

    # obf class -> list of (obf name, deobf name, obf-typed args).
    by_obf = {}
    for deobf, rows in methods.items():
        o = obf_of[deobf]
        by_obf[o] = [(ob, de, [obf_type(a) for a in args]) for ob, de, args in rows]

    with zipfile.ZipFile(inner) as z:
        names = sorted(
            n[: -len(".class")].replace("/", ".")
            for n in z.namelist()
            if n.endswith(".class") and n[: -len(".class")].replace("/", ".") in classes
        )

    head = re.compile(r"^\s+(?:[\w$<>.,\[\] ]+ )?([\w$<>]+)\((.*?)\)(?: throws .*)?;$")
    get = re.compile(r"getstatic\s+#\d+\s+// Field " + re.escape(owner_obf) + r"\.(\w+):")
    reads = set()
    for i in range(0, len(names), BATCH):
        batch = names[i : i + BATCH]
        out = subprocess.run(
            ["javap", "-c", "-p", "-classpath", str(inner), *batch],
            capture_output=True,
            text=True,
        )
        if out.returncode != 0:
            raise RuntimeError(out.stderr)
        cls = None
        meth = None
        for line in out.stdout.splitlines():
            m = re.match(r"^(?:.*\s)?(?:class|interface|enum) (\S+)", line)
            if m and not line.startswith(" "):
                cls = m.group(1).split("<")[0]
                meth = None
                continue
            m = head.match(line)
            if m and cls is not None:
                ob = m.group(1)
                args = [
                    a.strip().replace("...", "[]")
                    for a in strip_generics(m.group(2)).split(",")
                    if a.strip()
                ]
                if ob == cls.split(".")[-1]:
                    meth = "<init>"
                elif ob == "{}":
                    meth = "<clinit>"
                else:
                    # A type variable erases to Object, the mappings' spelling.
                    args = [
                        "java.lang.Object" if re.fullmatch(r"[A-Z]\w{0,2}", a) else a
                        for a in args
                    ]
                    cands = [de for o, de, a in by_obf.get(cls, []) if o == ob and a == args]
                    meth = cands[0] if cands else f"{ob}?"
                continue
            if line.strip() == "static {};":
                meth = "<clinit>"
                continue
            m = get.search(line)
            if m and cls is not None and m.group(1) in field_of:
                reads.add((field_of[m.group(1)], classes.get(cls, cls), meth or "?"))
    return reads, len(names)


def main(argv):
    if len(argv) != 5:
        print(__doc__, file=sys.stderr)
        return 2
    jar, mappings, registries, work = argv[1:]
    if digest(jar, "sha256") != SERVER_SHA256:
        print(f"refused: {jar} is not the pinned server jar", file=sys.stderr)
        return 1
    if digest(mappings, "sha1") != MAPPINGS_SHA1:
        print(f"refused: {mappings} is not the pinned server mappings", file=sys.stderr)
        return 1
    if digest(registries, "sha256") != REGISTRIES_SHA256:
        print(f"refused: {registries} is not the pinned registries summary", file=sys.stderr)
        return 1
    reg = sorted(json.loads(pathlib.Path(registries).read_text())["data_component_type"])

    work = pathlib.Path(work)
    work.mkdir(parents=True, exist_ok=True)
    inner = work / "server-1.21.11.jar"
    with zipfile.ZipFile(jar) as z:
        inner.write_bytes(z.read("META-INF/versions/1.21.11/server-1.21.11.jar"))

    _, fields, _ = parse_mappings(pathlib.Path(mappings).read_text())
    labels = {}
    missing = []
    for comp in reg:
        name = comp.upper().replace("/", "_")
        if name not in fields[COMPONENTS]:
            missing.append(comp)
        else:
            labels[name] = comp
    if missing:
        print(f"no DataComponents field for: {missing}", file=sys.stderr)
        return 1
    try:
        reads, read_count = field_readers(inner, pathlib.Path(mappings).read_text(), COMPONENTS, labels)
    except RuntimeError as e:
        print(e, file=sys.stderr)
        return 1
    for comp, c, meth in sorted(reads):
        if c == COMPONENTS:
            continue
        print(f"{comp}\t{c}\t{meth}")
    read = {r[0] for r in reads if r[1] != COMPONENTS}
    print(f"# summary: {len(reg)} components, {len(read)} with a reader, {read_count} classes read")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
