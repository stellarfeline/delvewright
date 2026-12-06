#!/usr/bin/env python3
"""One authority on what a gallery build POINT is, and how it becomes a campaign.

A **build point** of the gallery domain (spec-0039 §3) is the primary campaign,
or the primary with one overlay's files laid over it, or the primary with one
probe's. Nothing downstream can use `gallery/` directly: the directory carries
`baseline/`, `overlays/` and `probes/` beside its stage documents, so it is the
domain's SOURCE and not a campaign directory. Materialising is what turns one
point of it into a campaign, and this is the only place that happens.

## Why this is a module rather than a function in each caller

It was a function in each caller, and the two had drifted into meaning different
things. `tools/ci/gallery-baseline.py` held the one that BUILDS — it strips the
three non-campaign directories, so what `delvec` compiles is the campaign and
nothing else. `tools/ci/check-gallery-coverage.py` held one that only ever had to
survive a schema walk, so it stripped nothing and skipped a different pair of
manifest files. Two consequences, and the second is the one that is structural:

* a round that needed to build a domain point read the coverage checker's copy
  first, took the validate-only one, and had to work the difference out of the
  repository by hand;
* the two tools were judging different objects. The coverage gate validates a
  materialised point; the baseline compiles one; and "the point" meant a tree
  with `overlays/` nested inside it in the first case and without in the second.
  Benign today, because `delvec` reads stage documents by name — and exactly the
  shape that stops being benign the moment anything walks a campaign directory.

A third copy is what this module exists to make unnecessary. It is also what
`tools/tests/test_gallery_domain.py` refuses.

## What the union costs each caller

Nothing either one was relying on. The strip set is `baseline`, `overlays`,
`probes`, none of which a campaign document ever names; the skip set is the union
`overlay.json` + `probe.json`, and an overlay carries no probe manifest nor a
probe an overlay manifest, so each caller skips exactly what it skipped before.
What both gain is that the tree the coverage gate validates is now, byte for
byte, the tree the baseline compiles and `tools/ci/gallery-build.py` writes to disk.

## A probe is the primary PLUS A DECLARED EDIT, and that is structural

An overlay ships whole stage documents on purpose: it is a parameter point of the
one campaign, and the documents it carries really are different documents. A
probe is a different object. It exists to show that the engine refuses ONE thing,
so everything in it except that one thing is meant to be the primary — and while
it shipped whole copies, nothing anywhere compared the copy to what it was a copy
OF. Measured across the fifteen probes on the tree this landed on, eight had
drifted: five quest probes carried a `quests.json` 113 paths away from the
primary and one path away from the primary *as it stood the day the probe was
written*; `sound-at-actor` had never been a copy of the primary at all, missing a
whole quest and every actor the gallery had gained since.

Drift there is not cosmetic. A probe that reds for a reason other than the one it
names proves nothing about the rule it claims — the vacuity mode the coverage
gate exists to refuse — and it is invisible right up until the day the stale copy
happens to trip a different diagnostic first.

So a probe's perturbation is a **declared edit** rather than a copy: `probe.json`
carries a `patch` array of JSON-pointer operations over the primary's documents,
applied here, at materialisation. Drift then cannot happen, because there is no
second copy to drift: everything the probe does not name comes from the primary
on every run, and an edit whose path the primary no longer has is a refusal
naming the probe and the path rather than a silent change of subject.

A probe may still ship a whole FILE, and exactly one shape needs to: a document
the primary does not have at all (`site-plan.json`, `detail-plan.json` — the
map-pipeline documents the primary cannot carry, since
`DW0839` refuses a campaign holding both `areas[]` and a site plan). There is
nothing for such a file to drift from. A file that SHADOWS a primary document is
refused: that is the copy this exists to end.

## A probe of an overlay point

A refusal that only a map-pipeline campaign can reach — a gated connection's
bar, its opener, its separation (spec-0107) — has no subject on the primary,
which carries `areas[]` and no site plan. Such a probe names the overlay it
perturbs in `probe.json`'s `point` (`"point": "site-plan"`): it is then that
overlay point, materialised exactly as the overlay's own build is, plus its
declared edit, whose `doc` names the point's document (`quests.json`, not
`overlays/site-plan/quests.json`). Nothing is copied: the overlay's documents
come from the overlay on every run, and the edit is the probe's whole content.
"""

from __future__ import annotations

import atexit
import json
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
GALLERY = REPO / "gallery"

# Beside the stage documents, and never part of a campaign: the committed
# expected-warnings ledger, the sculpt forms (library assets `gallery-prefabs.py` sculpts into the
# prefab directory), the overlay set, the refusal probes, and `.out/`, where a
# `delvec trial gallery` run leaves its ledger and logs (gitignored, never a stage
# document: a copied ledger would be read by a probe's own trial). A point is the
# gallery MINUS these, plus at most one of the points inside them.
NOT_CAMPAIGN = (".out", "baseline", "forms", "overlays", "prefab-generator", "probes")

# A point's own manifest — what it declares it binds, or which refusal it
# demonstrates — is tooling metadata, never a stage document.
POINT_MANIFESTS = ("overlay.json", "probe.json")

# The three edits a probe may declare. `add` and `replace` are kept apart rather
# than folded into one forgiving verb precisely because the distinction is what
# makes drift visible: an `add` onto a key the primary has gained since is a
# refusal here, where a permissive `set` would silently overwrite it.
PATCH_OPS = ("add", "remove", "replace")


class PatchError(Exception):
    """A declared edit that does not apply to the primary as it now stands.

    Raised rather than printed so the caller can name the probe, the document and
    the pointer in its own vocabulary — this module is a library and its refusals
    have to be catchable by the gate that reports them.
    """


def _unescape(token: str) -> str:
    """RFC 6901: `~1` is a `/` and `~0` a `~`, and the order of the two matters.

    The gallery's own keys need it — `obj/press-the-case` and `npc/marshal` are
    object KEYS with a slash in them, so a pointer that did not escape would name
    a path two levels deep that does not exist.
    """
    return token.replace("~1", "/").replace("~0", "~")


def _resolve(doc, pointer: str):
    """Walk a JSON pointer to the CONTAINER of its last token, and return both.

    Returns `(container, token)`. Everything above the last token must already
    exist: a probe declares an edit to a document it has read, so a pointer whose
    middle is missing is a probe that has lost track of the primary, not a
    request to create the intervening objects.
    """
    if pointer == "":
        raise PatchError("the empty pointer names the whole document, which no edit may replace")
    if not pointer.startswith("/"):
        raise PatchError(f"`{pointer}` is not a JSON pointer (RFC 6901 pointers start with `/`)")
    tokens = [_unescape(t) for t in pointer[1:].split("/")]
    node = doc
    for i, tok in enumerate(tokens[:-1]):
        where = "/" + "/".join(tokens[: i + 1])
        if isinstance(node, dict):
            if tok not in node:
                raise PatchError(f"`{pointer}` does not apply: the primary has no `{where}`")
            node = node[tok]
        elif isinstance(node, list):
            if not tok.isdigit() or int(tok) >= len(node):
                raise PatchError(
                    f"`{pointer}` does not apply: the primary's `{where}` is not an "
                    f"element of a {len(node)}-item array"
                )
            node = node[int(tok)]
        else:
            raise PatchError(
                f"`{pointer}` does not apply: the primary's `{where}` is a scalar, "
                "so nothing is nested under it"
            )
    return node, tokens[-1]


def apply_patch(doc, ops: list[dict]):
    """Apply one document's declared edits, in order, refusing anything that misses.

    In order, because `add` onto an array is positional and two adds at the same
    index are not the same patch in either sequence. Every refusal names the
    pointer, since the pointer is what a reader has to go and look at.
    """
    for op in ops:
        verb = op.get("op")
        pointer = op.get("path", "")
        if verb not in PATCH_OPS:
            raise PatchError(f"`{verb!r}` is not one of {', '.join(PATCH_OPS)}")
        node, token = _resolve(doc, pointer)
        has_value = "value" in op
        if verb in ("add", "replace") and not has_value:
            raise PatchError(f"`{verb}` at `{pointer}` carries no `value`")
        if verb == "remove" and has_value:
            raise PatchError(f"`remove` at `{pointer}` carries a `value`, which it cannot use")
        if isinstance(node, dict):
            present = token in node
            if verb == "add" and present:
                raise PatchError(
                    f"`add` at `{pointer}` does not apply: the primary already has that key "
                    "(an edit that means to overwrite says `replace`, so that a key the "
                    "primary GAINS is a red rather than a silent overwrite)"
                )
            if verb in ("remove", "replace") and not present:
                raise PatchError(f"`{verb}` at `{pointer}` does not apply: the primary has no such key")
            if verb == "remove":
                del node[token]
            else:
                node[token] = op["value"]
        elif isinstance(node, list):
            if verb == "add":
                idx = len(node) if token == "-" else None
                if idx is None:
                    if not token.isdigit() or int(token) > len(node):
                        raise PatchError(
                            f"`add` at `{pointer}` does not apply: `{token}` is not an "
                            f"insertion point in a {len(node)}-item array"
                        )
                    idx = int(token)
                node.insert(idx, op["value"])
            else:
                if not token.isdigit() or int(token) >= len(node):
                    raise PatchError(
                        f"`{verb}` at `{pointer}` does not apply: the primary's array holds "
                        f"{len(node)} item(s)"
                    )
                if verb == "remove":
                    del node[int(token)]
                else:
                    node[int(token)] = op["value"]
        else:
            raise PatchError(f"`{pointer}` does not apply: its parent is a scalar")
    return doc


# A campaign's `content/` (spec-0144) holds files in the game's own formats, a
# function among them, which no JSON pointer reaches. An edit to one names the
# file as its `doc`, carries no `path`, and its `value` is the file's whole text.
CONTENT_DIR = "content/"


def is_content_file(doc) -> bool:
    """Whether an edit's `doc` names a file under the campaign's `content/`."""
    return isinstance(doc, str) and doc.startswith(CONTENT_DIR)


def _apply_file_op(dest: Path, op: dict) -> None:
    """Add, replace or remove one file under `content/`, refusing what misses.

    `add` onto a file the primary holds and `replace` or `remove` of one it does
    not are refusals, as for a JSON edit, so a primary that gains or loses the
    file turns the probe red instead of silently changing what it perturbs.
    """
    verb, rel = op.get("op"), op["doc"]
    if "path" in op:
        raise PatchError(
            f"`{rel}` is a file under `content/`, which an edit replaces whole: it carries "
            "no `path`"
        )
    if ".." in Path(rel).parts:
        raise PatchError(f"`{rel}` leaves the campaign directory")
    target = dest / rel
    present = target.is_file()
    if verb == "add" and present:
        raise PatchError(f"`add` of `{rel}` does not apply: the primary already holds it")
    if verb in ("remove", "replace") and not present:
        raise PatchError(f"`{verb}` of `{rel}` does not apply: the primary holds no such file")
    if verb == "remove":
        if "value" in op:
            raise PatchError(f"`remove` of `{rel}` carries a `value`, which it cannot use")
        target.unlink()
        return
    if not isinstance(op.get("value"), str):
        raise PatchError(f"`{verb}` of `{rel}` carries no `value` that is the file's text")
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_bytes(op["value"].encode("utf-8"))


def patch_ops(point: Path | None) -> list[dict]:
    """The edits a point declares, as an ordered list — empty for anything else.

    Read from `probe.json` rather than from a file beside it so that the thing a
    reader opens to learn what a probe TRIES is the same thing the machine
    applies. An overlay declares none: it ships whole documents by design.
    """
    if point is None:
        return []
    manifest = Path(point) / "probe.json"
    if not manifest.is_file():
        return []
    ops = json.loads(manifest.read_text()).get("patch") or []
    if not isinstance(ops, list):
        raise PatchError(f"`{manifest}` has a `patch` that is not a list of edits")
    return ops


def base_overlay(point: Path | None) -> Path | None:
    """The overlay a probe perturbs (`probe.json`'s `point`), or `None`.

    `None` for the primary, for an overlay and for a probe of the primary. A
    `point` that names no overlay is a refusal naming it.
    """
    if point is None:
        return None
    manifest = Path(point) / "probe.json"
    if not manifest.is_file():
        return None
    name = json.loads(manifest.read_text()).get("point")
    if name is None:
        return None
    overlay = GALLERY / "overlays" / str(name)
    if not isinstance(name, str) or not (overlay / "overlay.json").is_file():
        raise PatchError(f"names `point: {name!r}`, which is not an overlay of the gallery")
    return overlay


def shadowed_documents(point: Path | None) -> list[str]:
    """Files a probe ships that the PRIMARY also holds — the copy shape, by name.

    A probe's whole content except its declared edit is meant to be the primary,
    so a file of the same name is a second copy of a document nothing compares:
    it is how eight of the fifteen probes came to be up to 113 JSON paths away
    from what they claimed to be a perturbation of. A file the primary does NOT
    hold is a different object and is left alone — the map-pipeline documents are
    genuinely new, and there is nothing for them to drift from.
    """
    if point is None:
        return []
    point = Path(point)
    if not (point / "probe.json").is_file():
        return []
    out = []
    for f in sorted(point.rglob("*")):
        if not f.is_file() or f.name in POINT_MANIFESTS:
            continue
        rel = f.relative_to(point)
        base = base_overlay(point)
        if (GALLERY / rel).is_file() or (base is not None and (base / rel).is_file()):
            out.append(str(rel))
    return out


def probe_prefabs(prefabs: Path, dest: Path) -> int:
    """A probe run's own copy of the prefab directory; returns the files copied.

    `delvec detail` WRITES into the prefab directory it is handed, and a probe
    carrying a program is put through that verb (spec-0058). A probe that is
    not refused would then write its piece into the one directory every other
    point builds from, and the next build would be measured against a piece
    a probe made. So a probe detailing runs over a copy, made here because what
    a build point sees — the campaign and the library beside it — is decided in
    this module and nowhere else. `dest` is replaced, never merged, for the
    reason `materialise` replaces.
    """
    dest = Path(dest)
    _refuse_dangerous_dest(dest)
    shutil.rmtree(dest, ignore_errors=True)
    shutil.copytree(prefabs, dest)
    return sum(1 for p in dest.rglob("*") if p.is_file())


def overlays() -> list[str]:
    """The overlay names, derived from the directory — never a listed set.

    A listed set goes stale the first time an overlay is added, and goes stale
    silently.
    """
    d = GALLERY / "overlays"
    return sorted(p.name for p in d.iterdir() if p.is_dir()) if d.is_dir() else []


def build_id(overlay: str | None, lang: str) -> str:
    """The key one build of the domain is recorded under, in every baseline document.

    Shared because `gallery-build.py` cross-checks its own build against the
    manifest row the baseline run measured, and a second opinion about the KEY
    would let that cross-check silently compare a build against nothing.
    """
    return f"{overlay or 'primary'}.{lang}"


def languages() -> list[str]:
    """The languages the gallery declares beyond its source language `en`."""
    world = json.loads((GALLERY / "world.json").read_text(encoding="utf-8"))
    return list(world["content"].get("languages") or [])


def points(langs: list[str] | None = None, overlay_names: list[str] | None = None) -> list[tuple[str | None, str]]:
    """The builds of the domain (spec-0039 §3): the primary in `en` and in every
    declared language, plus each overlay in `en`. `(overlay or None, lang)` pairs.

    The one enumeration rule. Called with no arguments it reads this tree's
    gallery; `gallery-baseline.py` hands it another tree's languages and overlays,
    so both sides of a comparison are enumerated by the same rule over their own
    sources. A probe is never a point: it exists to be refused, and
    `check-gallery-coverage.py` runs it.
    """
    langs = languages() if langs is None else langs
    names = overlays() if overlay_names is None else overlay_names
    out: list[tuple[str | None, str]] = [(None, "en")]
    out += [(None, lang) for lang in langs if lang != "en"]
    out += [(name, "en") for name in names]
    return out


def trial_codes(tree: Path) -> set[str]:
    """The codes a build's trials can end in: every `code` of every line table
    of `<tree>/validation/trial-plan.json` (spec-0149 §8), the empty set where
    the build wrote no plan or no trial.

    The one answer to "is this probe's code a trial verdict", asked by the
    coverage gate of a probe's own build and by `check-gallery-trials.py` of
    the primary's: the object determines the kind.
    """
    plan = Path(tree) / "validation" / "trial-plan.json"
    if not plan.is_file():
        return set()
    doc = json.loads(plan.read_text())
    return {
        line["code"]
        for row in doc.get("trials", [])
        for line in row.get("lines", [])
        if isinstance(line.get("code"), str)
    }


def probes() -> list[str]:
    """The refusal probes' names, derived from the directory."""
    d = GALLERY / "probes"
    return sorted(p.name for p in d.iterdir() if p.is_dir()) if d.is_dir() else []


GENERATOR = GALLERY / "prefab-generator" / "Cargo.toml"
_GENERATED: Path | None = None


def generated_inputs() -> dict[str, Path]:
    """Where the gallery's generated, gitignored inputs are: a map of `skins`,
    `textures`, `design` and `terrain` to the directory holding each.

    They are build output of `gallery/prefab-generator`, which
    `tools/ci/gallery-prefabs.py` runs into the working tree before every gallery
    job, so a tree where that has run already holds them and they are used as
    they stand. A clean checkout holds none of them: the generator is then run
    HERE, once per process, with the arguments `gallery-prefabs.py` gives it, so
    a materialised point never depends on whether something ran first.
    """
    global _GENERATED
    in_tree = {
        "skins": GALLERY / "skins",
        "textures": GALLERY / "textures",
        "design": GALLERY / "design",
        "terrain": GALLERY / "overlays" / "site-plan" / "terrain",
    }
    if (
        in_tree["skins"].is_dir()
        and in_tree["textures"].is_dir()
        and (in_tree["design"] / "concept").is_dir()
        and (in_tree["terrain"] / "site.png").is_file()
    ):
        return in_tree
    if _GENERATED is not None and _GENERATED.is_dir():
        return {n: _GENERATED / n for n in in_tree}
    scratch = Path(tempfile.mkdtemp(prefix="dw-gallery-generated-"))
    atexit.register(shutil.rmtree, scratch, ignore_errors=True)
    pieces = scratch / "pieces"
    for d in ("pieces", "skins", "textures", "design", "terrain"):
        (scratch / d).mkdir()
    r = subprocess.run(
        [
            os.environ.get("CARGO", "cargo"), "run", "-q", "--locked", "--release",
            "--manifest-path", str(GENERATOR), "--", str(pieces),
            "--skins", str(scratch / "skins"),
            "--design", str(scratch / "design"),
            "--textures", str(scratch / "textures"),
            "--terrain", str(scratch / "terrain"),
        ],
        capture_output=True,
        text=True,
    )
    if r.returncode != 0:
        sys.stderr.write(r.stderr)
        raise SystemExit(f"error: the gallery generator exited {r.returncode}\n{r.stdout}")
    shutil.rmtree(pieces, ignore_errors=True)
    _GENERATED = scratch
    return {n: scratch / n for n in in_tree}


def _lay_generated_inputs(dest: Path) -> None:
    """Replace the copied (possibly absent, possibly stale) generated inputs in
    `dest` with the generator's. `design/cameras.json` is authored and stays."""
    gen = generated_inputs()
    for name in ("skins", "textures"):
        shutil.rmtree(dest / name, ignore_errors=True)
        shutil.copytree(gen[name], dest / name)
    design = dest / "design"
    design.mkdir(exist_ok=True)
    for entry in list(design.iterdir()):
        if entry.name == "cameras.json":
            continue
        shutil.rmtree(entry) if entry.is_dir() else entry.unlink()
    for entry in gen["design"].iterdir():
        if entry.name == "cameras.json":
            continue
        if entry.is_dir():
            shutil.copytree(entry, design / entry.name)
        else:
            shutil.copy2(entry, design / entry.name)
    # The heightmap is read by a site plan (`terrain/site.png`).
    if (dest / "site-plan.json").is_file():
        shutil.rmtree(dest / "terrain", ignore_errors=True)
        shutil.copytree(gen["terrain"], dest / "terrain")


def _lay(point: Path, dest: Path) -> None:
    """Lay one point's files over the primary already in `dest`.

    A file replaces the primary's of the same name, except an overlay's
    translation sidecars when its manifest says `"l10n": "delta"`: those are
    laid by `_inherit_l10n`, so the overlay states only what it changes.
    """
    delta = _l10n_mode(point) == "delta"
    for rel in _content_drops(point):
        target = dest / CONTENT_DIR / rel
        if not target.exists():
            raise PatchError(
                f"declares `content_drops` `{rel}`, which the primary's `content/` does not "
                "hold: a drop that removes nothing is bound to nothing"
            )
        if target.is_dir():
            shutil.rmtree(target)
        else:
            target.unlink()
    for f in sorted(point.iterdir()):
        if f.name in POINT_MANIFESTS:
            continue
        if delta and f.name == "l10n":
            _inherit_l10n(f, dest / "l10n")
        elif f.is_dir():
            shutil.copytree(f, dest / f.name, dirs_exist_ok=True)
        else:
            shutil.copy2(f, dest / f.name)
    if delta and not (point / "l10n").is_dir():
        raise PatchError(
            "declares `\"l10n\": \"delta\"` and ships no `l10n/` directory: a declaration "
            "that inherits nothing is bound to nothing"
        )


def _content_drops(point: Path) -> list[str]:
    """An overlay manifest's `content_drops`: paths under the primary's `content/`
    (a file, or a directory whole) the overlay's campaign does not carry.

    An overlay that is a different campaign — its own world and quest layer —
    inherits the primary's `content/` file by file, and a function that names a
    place its world does not hold cannot resolve there. Such an overlay names
    each part it leaves out, and nothing else changes: every other file still
    comes from the primary. A path outside `content/`, a non-list or an entry
    that is not a string is a refusal.
    """
    manifest = Path(point) / "overlay.json"
    if not manifest.is_file():
        return []
    drops = json.loads(manifest.read_text()).get("content_drops", [])
    if not isinstance(drops, list) or not all(isinstance(d, str) for d in drops):
        raise PatchError("declares a `content_drops` that is not a list of paths")
    for d in drops:
        if d.startswith("/") or ".." in Path(d).parts or not d:
            raise PatchError(f"declares `content_drops` `{d}`, which is not a path under `content/`")
    return drops


def _l10n_mode(point: Path) -> str | None:
    """An overlay manifest's `l10n` key: `delta`, or `None` when absent.

    Absent means the overlay's sidecars are whole statements that replace the
    primary's, as an overlay that is a different campaign (its own cast and
    quest layer) needs. Any other value is a refusal, not a second mode.
    """
    manifest = Path(point) / "overlay.json"
    if not manifest.is_file():
        return None
    mode = json.loads(manifest.read_text()).get("l10n")
    if mode not in (None, "delta"):
        raise PatchError(f"declares `\"l10n\": {mode!r}`; the one value is `\"delta\"`")
    return mode


def _inherit_l10n(delta_dir: Path, dest_dir: Path) -> None:
    """Lay an overlay's sidecars as deltas over the primary's, one rule.

    The effective sidecar of a language is the primary's with the overlay's
    entries over it, per key inside each of the sidecar's tables (`content`,
    `source`) and per top-level scalar. So a key the primary gains later
    reaches the overlay with no edit here, and the file the overlay keeps
    holds exactly what differs. Refused: a delta for a language the primary
    has no sidecar for (nothing to inherit: state it whole), and an entry equal
    to the primary's (it states what it does not change, and is a copy that can
    drift).
    """
    for f in sorted(delta_dir.iterdir()):
        base_file = GALLERY / "l10n" / f.name
        if f.suffix != ".json" or not base_file.is_file():
            raise PatchError(
                f"`l10n/{f.name}` is a delta and the primary has no sidecar `l10n/{f.name}` "
                "to inherit from: drop `\"l10n\": \"delta\"` and state it whole"
            )
        base = json.loads(base_file.read_text())
        delta = json.loads(f.read_text())
        merged = dict(base)
        same: list[str] = []
        for key, value in delta.items():
            if isinstance(value, dict) and isinstance(base.get(key), dict):
                table = dict(base[key])
                for k, v in value.items():
                    if table.get(k) == v:
                        same.append(f"{key}.{k}")
                    table[k] = v
                merged[key] = table
            else:
                if base.get(key) == value:
                    same.append(key)
                merged[key] = value
        if same:
            raise PatchError(
                f"`l10n/{f.name}` states {len(same)} entr{'y' if len(same) == 1 else 'ies'} equal "
                f"to the primary's ({', '.join(same[:3])}{', ...' if len(same) > 3 else ''}): a "
                "delta holds only what it changes"
            )
        dest_dir.mkdir(parents=True, exist_ok=True)
        (dest_dir / f.name).write_text(
            json.dumps(merged, indent=2, ensure_ascii=False, sort_keys=True) + "\n"
        )


def materialise(dest: Path, point: Path | None = None) -> int:
    """Write the campaign for one build point to `dest`; return the file count.

    `point` is an overlay or probe directory, or `None` for the primary. `dest`
    is REPLACED, not merged: a materialisation that leaves a file from a previous
    point behind is a campaign nobody authored, and the merge semantics the two
    original copies shared (`dirs_exist_ok=True` onto whatever was there) is how
    that would happen without a word of output.

    The count is returned rather than printed so that each caller can state it in
    its own binding line; a point that materialised zero files is a finding for
    the caller to name.

    A probe's `patch` is applied HERE rather than in the gate that reads it, so
    that every consumer of a probe point sees the same campaign — the same reason
    this module exists at all. A patch that does not apply raises `PatchError`,
    which the caller names the probe in.
    """
    dest = Path(dest)
    _refuse_dangerous_dest(dest)
    shutil.rmtree(dest, ignore_errors=True)
    shutil.copytree(GALLERY, dest)
    for junk in NOT_CAMPAIGN:
        shutil.rmtree(dest / junk, ignore_errors=True)
    if point is not None:
        base = base_overlay(point)
        if base is not None:
            _lay(base, dest)
        shadowed = shadowed_documents(point)
        if shadowed:
            raise PatchError(
                f"ships {', '.join(shadowed)}, which the primary also holds. A probe is "
                "the primary plus a declared edit: name the edit in `probe.json`'s "
                "`patch`, so nothing can drift from a copy nobody compares"
            )
        _lay(Path(point), dest)
        by_doc: dict[str, list[dict]] = {}
        for op in patch_ops(point):
            if is_content_file(op.get("doc")):
                _apply_file_op(dest, op)
                continue
            by_doc.setdefault(op.get("doc") or "", []).append(op)
        for rel, ops in by_doc.items():
            # An edit may target an OVERLAY's document, named by its path under
            # `overlays/<name>/`: that document is brought into the point as the
            # campaign's own — the probe is then the primary plus that overlay
            # document plus one declared edit, and nothing is a copy. Any other
            # path is a document of the primary, or a refusal.
            campaign_rel = _overlay_document(rel)
            if campaign_rel is not None and base is not None:
                raise PatchError(
                    f"declares an edit to `{rel}` and is a probe of the `{base.name}` point, "
                    "whose documents are already the point's: name the document itself"
                )
            if campaign_rel is not None:
                source = GALLERY / rel
                if not source.is_file():
                    raise PatchError(
                        f"declares an edit to `{rel}`, and no overlay holds that document"
                    )
                if (Path(point) / campaign_rel).is_file():
                    raise PatchError(
                        f"declares an edit to `{rel}` and also ships `{campaign_rel}` — a copy "
                        "of the document it edits, which nothing compares. Ship neither; the "
                        "edit brings the overlay's document in"
                    )
                shutil.copy2(source, dest / campaign_rel)
                rel = campaign_rel
            target = dest / rel
            if not rel or not target.is_file():
                raise PatchError(
                    f"declares an edit to `{rel}`, which is not a document of the primary"
                )
            doc = json.loads(target.read_text())
            try:
                apply_patch(doc, ops)
            except PatchError as e:
                raise PatchError(f"`{rel}`: {e}") from None
            target.write_text(json.dumps(doc, indent=2, ensure_ascii=False, sort_keys=True) + "\n")
    _lay_generated_inputs(dest)
    return sum(1 for p in dest.rglob("*") if p.is_file())


def _overlay_document(rel: str) -> str | None:
    """`overlays/<name>/<document>` -> `<document>`, or `None` for any other path.

    Exactly one directory level under `overlays/`: an overlay is flat beside its
    manifest, and a deeper path is not a shape a build point has.
    """
    parts = Path(rel).parts
    if len(parts) == 3 and parts[0] == "overlays" and parts[2] not in POINT_MANIFESTS:
        return parts[2]
    return None


def _refuse_dangerous_dest(dest: Path) -> None:
    """This function deletes `dest`. Two families it must never be handed.

    Not defensiveness for its own sake: every caller passes a path built from a
    command-line default, and the cost of one wrong default here is the gallery
    source itself. Asked of the RESOLVED path, because a relative `--src gallery`
    and an absolute one are the same directory and only one of them looks alarming.
    """
    r = dest.resolve()
    if r == GALLERY or GALLERY in r.parents:
        raise SystemExit(
            f"error: refusing to materialise over `{r}` — that is the gallery source, "
            "which is the input every build point is copied FROM"
        )
    if r in GALLERY.parents:
        raise SystemExit(
            f"error: refusing to materialise over `{r}` — it contains the gallery"
        )


def main(argv: list[str] | None = None) -> int:
    """`gallery_domain.py materialise DEST [--point NAME]` — one point, for a shell caller.

    `tools/ci/determinism-subject.sh` builds the primary on two hosts and needs
    the campaign this module materialises; a shell script has no other way to
    reach the one authority.
    """
    import argparse

    ap = argparse.ArgumentParser(description="Materialise one point of the gallery domain.")
    sub = ap.add_subparsers(dest="cmd", required=True)
    m = sub.add_parser("materialise", help="write the campaign for one point to DEST")
    m.add_argument("dest", type=Path)
    m.add_argument("--point", default="primary", help="`primary` or an overlay name (default `primary`)")
    p = sub.add_parser(
        "probes",
        help="write the campaign of every refusal probe to DEST/<probe> (spec-0151 criterion 6)",
    )
    p.add_argument("dest", type=Path)
    p.add_argument("names", nargs="*", help="only these probes (default: every one)")
    args = ap.parse_args(argv)
    if args.cmd == "probes":
        names = probes()
        if not names:
            raise SystemExit(f"error: `{GALLERY / 'probes'}` holds ZERO probes")
        unknown = [n for n in args.names if n not in names]
        if unknown:
            raise SystemExit(f"error: no probe is named {', '.join(unknown)}")
        names = args.names or names
        args.dest.mkdir(parents=True, exist_ok=True)
        files = 0
        for name in names:
            try:
                n = materialise(args.dest / name, GALLERY / "probes" / name)
            except PatchError as e:
                raise SystemExit(f"error: probe `{name}` {e}") from None
            if n == 0:
                raise SystemExit(f"error: materialising probe `{name}` wrote ZERO files")
            files += n
        print(
            f"gallery_domain: {len(names)} probe(s) materialised, {files} file(s) into `{args.dest}`"
        )
        return 0
    if args.point == "primary":
        point = None
    elif args.point in overlays():
        point = GALLERY / "overlays" / args.point
    else:
        raise SystemExit(f"error: `{args.point}` is not `primary` or an overlay of the gallery")
    n = materialise(args.dest, point)
    if n == 0:
        raise SystemExit(f"error: materialising `{args.point}` wrote ZERO files")
    print(f"gallery_domain: `{args.point}` materialised, {n} file(s) into `{args.dest}`")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
