#!/usr/bin/env python3
"""Every surface the DSL declares is written somewhere in the gallery (spec-0039).

## The defect this exists to end

A surface no campaign exercises is a surface **nothing has ever compiled end to
end**. That is not a hypothetical: on the tree this gate landed on, the entire
authored corpus — four campaigns and twenty-eight fixtures — bound 524 of 800
declared units, and the 276 it missed had never been written by anything, ever.
Two of them turned out to be unbuildable at any version the moment somebody
tried; nobody had, for as long as they had existed.

The engine's only real build gate before this one pointed at the **content
repo**, at a pinned SHA. That pin lags the engine by construction, so it
structurally cannot cover a surface landed in the pull request under review —
and the campaigns behind it are approved creative artifacts no engine change may
edit. The gallery is engine-owned and same-repo, so an element lands in the same
commit as the surface it exercises.

## The verdict

Every unit is one of exactly two things (§3 — there is no third kind, and no
free-text exemption):

- **bound** — written somewhere in the binding domain (primary + overlays);
- **refusal-proven** — a committed probe writes it and `delvec validate` refuses
  it with the ledgered code at the gallery's `dsl_version`.

A probe may also declare **no unit at all**, and then it is not an exemption but
a **refusal demonstration**: a document the engine says no to, committed so that
the refusal is re-run rather than remembered. The distinction is real and worth
the two lines it costs. Some rules are about a *combination* of surfaces both of
which are perfectly writable — `DW0839` refuses a campaign that carries `areas[]`
AND a site plan, and every unit involved is bound — so there is no unit for such
a probe to discharge, and demanding one would either force it to claim a unit the
domain already binds (which this tool refuses by name, correctly) or leave the
rule with no committed artifact at all. Such a probe is held to the same two
obligations as any other: it must be refused, and it must be refused with the
code it names.

Anything else is a **red naming the unit**. The refusal half is the
vacuity-mode-6 hardening: the escape hatch demands a machine-produced refusal,
which "nobody authored it" — the defect this gate exists to catch — cannot
supply.

## Legibility

Coverage that is complete and unreadable satisfies the tool and fails the
artifact. `--index` writes a reader-facing map from every element to the units it
binds and back, and the refusal probes are rendered with the *reason* the engine
refuses them, because a probe is the clearest demonstration the gallery can make
of what the engine checks — each one is a thing the engine correctly says no to.

## A probe is the primary plus a declared edit

A probe used to ship whole stage documents, and nothing compared the copy to what
it was a copy of: eight of the fifteen had drifted, one of them by 515 JSON
paths, and each was being refused with several diagnostics before its own code
was ever reached. So the perturbation is DECLARED — `probe.json` carries a
`patch` of JSON-pointer edits, applied by `gallery_domain` while it makes the
point — and this tool refuses one whose pointer the primary no longer has, naming
the probe and the pointer. A probe may still ship a document the primary does not
hold; it may not ship a second copy of one it does.

## Binding count

Every run prints units enumerated, bound, refusal-proven, the number of authored
documents walked, and — for the probes — how many were examined, how many carry a
declared edit, how many JSON paths those edits touch, and how many documents of
their own the probes ship. **Enumerating zero units is a red** and so is walking
zero documents: a gate that matched nothing is vacuous, not a pass (CLAUDE.md).
So is a probe that perturbs nothing — it materialises the primary unchanged and
is then refused, or not, by whatever the primary does, which is a refusal about
some other document wearing this probe's name.

## Shards

The probes' engine runs are the gate's whole cost, so they are split across
jobs. `--shard K/N` runs only the probes whose position in the sorted probe
listing is K-1 modulo N, judges each exactly as the whole run does, and writes
`--shard-report`: every probe it examined, with what it declared, the phase
that refused it and a canonical hash of the probe's committed files. It states
no verdict. A shard that examines zero probes is a red.

## From the primary's store

Each probe is built from the primary's store (spec-0151 §10): the primary is
built once, cold, and its `.out/proofs/` is linked into each probe's campaign
before the probe's `delvec build`, so a check whose facts the probe's edit did
not move is kept and only the checks it moved run. A pass kept across an edit
that should have run its check leaves the probe unrefused, and the gate is red.
Every run that builds a probe prints how many checks its probe builds kept and
ran, read from each build's own proof ledger; a run whose probe builds kept zero
is a red, a store nobody read.

`--shard-reports DIR` is the aggregate: it runs no probe, reads every shard
report in DIR, and refuses unless they declare one N, hold every K from 1 to N
exactly once, each examined at least one probe, each examined exactly its
partition of the listing in this checkout, and each probe's hash matches the
committed files. Only then are the discharges computed — by the same
`probe_discharges` the whole run uses — and the verdict stated.
"""

from __future__ import annotations

import argparse
import contextlib
import hashlib
import io
import json
import os
import shutil
import signal
import subprocess
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "lib"))
import gallery_domain  # noqa: E402
import parallel  # noqa: E402
from delvec_bin import resolve as resolve_delvec  # noqa: E402
from gallery_units import FILE_KEY, Binder, Enumerator, ledger_stages, stage_files  # noqa: E402

REPO = Path(__file__).resolve().parents[2]
GALLERY = REPO / "gallery"


def die(msg: str) -> "None":
    print(f"error: {msg}", file=sys.stderr)
    raise SystemExit(1)


class ProbeRefusal(Exception):
    """A refusal raised inside a probe's run, which may be on a worker thread.

    It carries the message and the walk prints it through `die` at the probe's
    own place in the order, so a concurrent run says what the serial run said,
    where it said it.
    """


# The non-stage documents the gallery binds beside the stage documents, each by
# the `delvec schema --stage <name>` export that declares it. Only the NAME of
# the export is here; the export states its own path (`gallery_units.FILE_KEY`)
# and the units come from the schema exactly as a stage document's do. The camera
# record is one (spec-0079 §7): until it was, the gate enumerated 0 of its units.
# The sculpt form is another (spec-0087 §7.4): a library asset whose export names
# a GLOB (`forms/*.json`), so every form the gallery keeps is bound.
RECORD_EXPORTS = ("cameras", "sculpt-form")


def schema_export(delvec: Path) -> dict:
    r = subprocess.run(
        [str(delvec), "schema", "--stage", "all"], capture_output=True, text=True
    )
    if r.returncode != 0:
        die(f"`delvec schema --stage all` exited {r.returncode}: {r.stderr.strip()}")
    export = json.loads(r.stdout)
    for name in RECORD_EXPORTS:
        r = subprocess.run(
            [str(delvec), "schema", "--stage", name], capture_output=True, text=True
        )
        if r.returncode != 0:
            die(f"`delvec schema --stage {name}` exited {r.returncode}: {r.stderr.strip()}")
        doc = json.loads(r.stdout)
        if not doc.get(FILE_KEY):
            die(
                f"`delvec schema --stage {name}` names no file under `{FILE_KEY}`, so "
                "there is no document to bind its units against"
            )
        if name in export:
            die(f"`delvec schema --stage all` already exports a document named `{name}`")
        export[name] = doc
    return export


def record_line(
    export: dict, units: dict, bound_ids: set, proven: set
) -> tuple[str, list[str]]:
    """The record documents' own units — enumerated from their exports and
    declared by no stage document — with their counts, and the ones in neither
    state. `schema_export` refuses an export missing any of `RECORD_EXPORTS`, so
    a record absent here is a test's miniature export, never a real run."""
    lines, neither = [], []
    for name in (n for n in RECORD_EXPORTS if n in export):
        own = sorted(u for u, unit in units.items() if unit.stages == (name,))
        b = [u for u in own if u in bound_ids]
        p = [u for u in own if u in proven]
        n = [u for u in own if u not in bound_ids and u not in proven]
        neither += n
        lines.append(
            f"record `{name}`: {len(own)} unit(s) enumerated from `delvec schema --stage "
            f"{name}`, {len(b)} bound, {len(p)} refusal-proven, {len(n)} in NEITHER state"
            + (f" ({', '.join(n)})" if n else "")
            + (
                f"; Camera.sky {'bound' if 'Camera.sky' in bound_ids else 'NOT bound'}"
                if name == "cameras"
                else ""
            )
            + "."
        )
        if not own:
            die(
                f"the `{name}` export enumerated ZERO units of its own. The record is "
                "then bound by nothing, which is the vacuity this line exists to end."
            )
    return "\n".join(lines), neither


def load_stage_docs(campaign: Path, export: dict) -> dict[str, list[dict]]:
    """stage -> the documents of it the campaign holds. A stage document or a
    record at one path gives one; an export that names a glob (the sculpt forms)
    gives every file it matches, in name order."""
    out: dict[str, list[dict]] = {}
    for stage, fn in stage_files(export).items():
        paths = sorted(campaign.glob(fn)) if "*" in fn else [campaign / fn]
        docs = [json.loads(p.read_text()) for p in paths if p.is_file()]
        if docs:
            out[stage] = docs
    return out


def materialise(base: Path, overlay: Path, dest: Path) -> None:
    """A build of the domain: the primary, with the overlay's or probe's files on top.

    An overlay is a **parameter point of the one gallery**, never a second
    gallery (§3): it ships only the stage files it changes, so a drift in the
    primary reaches it automatically and it cannot quietly become a fork.

    What a point IS lives in `gallery_domain`, which is also what
    `tools/ci/gallery-baseline.py` builds and what `tools/ci/gallery-build.py` writes
    to disk. This tool used to answer that question itself and answered it
    slightly differently, so the tree it validated was not the tree anything
    compiled — a divergence nothing could have reported.
    """
    assert base == GALLERY, f"the domain has one source and it is `{GALLERY}`, not `{base}`"
    gallery_domain.materialise(dest, overlay)


def materialise_point(kind: str, point: Path, dest: Path) -> None:
    """`materialise`, with the point NAMED in whatever it refuses with.

    `gallery_domain` is a library: it raises rather than printing, because the
    tree it is handed is the caller's subject and only the caller knows what to
    call it. Every refusal it can raise is about one probe's declared edit, and a
    refusal that does not say WHICH probe sends the reader through fifteen
    directories to find out.
    """
    try:
        materialise(GALLERY, point, dest)
    except gallery_domain.PatchError as e:
        die(f"{kind} `{point.name}` {e}")


def ledger_document(out: Path, file: str, pointer: str):
    """The binding document a build's ledger holds at `pointer` (RFC 6901)."""
    path = out / file
    if not path.is_file():
        die(
            f"`{path}` is absent: `--build-out` is not a build of the gallery whose "
            "ledger states the stage it is asked for"
        )
    doc = json.loads(path.read_text())
    for tok in [t.replace("~1", "/").replace("~0", "~") for t in pointer.split("/")[1:]]:
        if not isinstance(doc, dict) or tok not in doc:
            die(f"`{path}` holds nothing at `{pointer}`")
        doc = doc[tok]
    return doc


def bind(enumerator: Enumerator, export: dict, docs: dict[str, list[dict]], label: str):
    b = Binder(enumerator)
    for stage, documents in docs.items():
        for doc in documents:
            b.walk(export[stage], doc, label)
    return b


# The engine's refusal statuses (`docs/reference/compiler.md`, "Exit codes"):
# a validation, an analysis or a build failure. Any other non-zero status is not
# a verdict — `>= 10` is an internal error, a panic exits 101, and a negative
# status is the signal that killed the run (the kernel's out-of-memory killer
# sends SIGKILL).
REFUSAL_STATUSES = {1: "validation", 2: "analysis", 3: "build"}


def _codes(r: subprocess.CompletedProcess) -> list[str]:
    """The codes the run REFUSED with: its `--json` lines of severity `error`.

    A warning that carries a probe's code is not a refusal with it: a run
    refused for one reason while it warned with another code proves nothing
    about the code it warned with.
    """
    codes = []
    for line in (r.stdout + r.stderr).splitlines():
        line = line.strip()
        if not line.startswith("{"):
            continue
        try:
            d = json.loads(line)
        except json.JSONDecodeError:
            continue
        if isinstance(d, dict) and d.get("severity") == "error":
            codes.append(d.get("code"))
    return [c for c in codes if c]


def store_line(records: list[dict]) -> str:
    """How many checks the probes' builds kept from the primary's store, and ran."""
    built = [r for r in records if r.get("checks")]
    kept = sum(r["kept"] for r in built)
    checks = sum(r["checks"] for r in built)
    return (
        f"probes from the primary's store: {len(built)} of {len(records)} probe(s) reached a "
        f"build with a proof ledger; their builds kept {kept} and ran {checks - kept} of "
        f"{checks} check(s)."
    )


def prime_store(delvec: Path, prefabs: Path, tmp: Path, cache: Path | None) -> Path:
    """The primary, materialised and built cold: the store every probe builds from.

    Returns the primary's `.out/proofs/`. A primary that does not build, or
    builds and leaves no store, is a refusal: every probe would then build
    from nothing, and the gate would read no store while saying it did.
    """
    primary = tmp / "primary"
    materialise(GALLERY, None, primary)
    env = {**os.environ, "DELVEC_REACH_CACHE": str(cache)} if cache else None
    out = tmp / "primary-out"
    b = parallel.run(
        [str(delvec), "build", str(primary), "-o", str(out), "--prefabs", str(prefabs), "--cold"],
        kind="delvec build",
        env=env,
    )
    shutil.rmtree(out, ignore_errors=True)
    if b.returncode != 0:
        die(
            f"the gallery's primary does not build (exit {b.returncode}), so no probe has a "
            f"store to build from:\n{b.stderr[-2000:]}"
        )
    store = primary / ".out" / "proofs"
    held = sorted(store.glob("*.proof")) if store.is_dir() else []
    if not held:
        die(f"the primary's cold build left no proof in `{store}`: a store nobody wrote")
    return store


class PrimaryStore:
    """The primary's store, built on a thread of its own while the probes run.

    A probe that `validate` or `detail` refuses needs no store, so those run
    beside the primary's build; a probe that reaches `delvec build` waits for
    it (`get`). A refusal the build raised is raised again to every caller.
    """

    def __init__(self, delvec: Path, prefabs: Path, tmp: Path, cache: Path | None):
        import threading

        self._store: Path | None = None
        self._error: BaseException | None = None

        def build() -> None:
            try:
                self._store = prime_store(delvec, prefabs, tmp, cache)
            except BaseException as e:  # noqa: BLE001 — handed to every caller
                self._error = e

        self._thread = threading.Thread(target=build, name="primary-store", daemon=True)
        self._thread.start()

    def get(self) -> Path | None:
        self._thread.join()
        if self._error is not None:
            raise self._error
        return self._store


def seed_store(store: "Path | PrimaryStore | None", campaign: Path) -> None:
    """Link the primary's store into a probe's campaign (`<campaign>/.out/proofs/`).

    Hard links: a build replaces a store file by writing a new one and renaming
    it over the old, so a probe's build never writes into the primary's files.
    The store is flat, one file a check (spec-0151 §10.9); a directory in it is
    a store this gate does not know how to seed, and is refused.
    """
    if isinstance(store, PrimaryStore):
        store = store.get()
    if store is None:
        return
    dest = campaign / ".out" / "proofs"
    shutil.rmtree(dest, ignore_errors=True)
    dest.mkdir(parents=True)
    for f in sorted(store.iterdir()):
        if not f.is_file():
            die(f"the primary's store holds `{f.name}`, which is not a file: a store is one file a check")
        os.link(f, dest / f.name)


def store_counts(campaign: Path) -> tuple[int, int] | None:
    """`(kept, checks)` from a probe build's proof ledger, or `None` where no
    build left one (a probe `validate` or `detail` refused)."""
    path = campaign / ".out" / "proof-ledger.json"
    if not path.is_file():
        return None
    doc = json.loads(path.read_text())
    return int(doc.get("kept", 0)), int(doc.get("checks", 0))


def run_probe(
    delvec: Path,
    campaign: Path,
    prefabs: Path,
    cache: Path | None = None,
    code: str | None = None,
    store: "Path | PrimaryStore | None" = None,
) -> tuple[int, list[str], str]:
    """Put a probe through the engine and report how it was refused.

    **`detail` first where the probe carries a program, then `validate`, then
    `build`** — and the last half is not an
    optimisation, it is what makes the probe mechanism able to express a whole
    class of rule at all. A probe naming a code the DOCUMENT-level phase cannot
    reach — every geometry and emission refusal, which needs resolved anchor
    cells and therefore a plan — is accepted by `validate` and was then failed
    here as *"the engine no longer refuses what this code says it refuses"*: a
    false red, in the one direction that reads as a finding about the engine.
    So the refusal hatch was silently unavailable to `DW0359`, `DW0422`,
    `DW0878` and their whole family, and nothing said so.

    `cache`, when given, is the reach graph's node-bank directory every probe
    of the run shares (`DELVEC_REACH_CACHE`, `docs/reference/compiler.md`):
    the probes are the primary plus one edit, so the nodes the first build
    flew answer the rest, and an answer from the bank is the answer flying
    gives.

    A campaign `validate` already refuses never reaches the build, so the
    fifteen probes that predate this pay nothing. The phase that produced the
    refusal is returned with it, so the index says which one looked.

    **A trial probe** (spec-0149 §14) is accepted by every phase here: its code
    is a verdict of `delvec trial`, which judges the play on a running server.
    Which it is, is read from the object, never from what the probe declares:
    a build that accepts the probe and whose own `validation/trial-plan.json`
    names `code` in a line table is returned as phase `trial`, with the code,
    and its verdict is the `gallery trials` job's (`check-gallery-trials.py`,
    which asks the same question of the same file through
    `gallery_domain.trial_codes`). An unwritten unit writes no plan line, so it
    cannot supply this.
    """
    env = {**os.environ, "DELVEC_REACH_CACHE": str(cache)} if cache else None
    # **A probe that ships a program is refused where the program is entered.**
    # `delvec detail` is the event that begins detail work for a program
    # (spec-0058): it binds the handing, expands and judges before any file is
    # written, and its refusals — a handed name nothing hands, an opening off
    # its seam, an owed name no mark answers — fire on the program, ahead of
    # any verdict `validate` would give the campaign around it. So where the
    # materialised point carries `programs/`, `detail --all` runs first, over a
    # scratch copy of the prefab directory so a probe that is NOT refused
    # cannot write into the directory every other point builds from.
    if (campaign / "programs").is_dir():
        scratch = Path(tempfile.mkdtemp(prefix="gallery-probe-prefabs-")) / "prefabs"
        try:
            if gallery_domain.probe_prefabs(prefabs, scratch) == 0:
                raise ProbeRefusal(
                    f"the prefab directory `{prefabs}` copied for the probe holds no file"
                )
            d = parallel.run(
                [str(delvec), "--prefabs", str(scratch), "detail", str(campaign), "--all", "--json"],
                kind="delvec detail",
                env=env,
            )
            if d.returncode != 0:
                return d.returncode, _codes(d), "detail"
        finally:
            shutil.rmtree(scratch.parent, ignore_errors=True)
    v = parallel.run(
        [str(delvec), "validate", str(campaign), "--prefabs", str(prefabs), "--json"],
        kind="delvec validate",
        env=env,
    )
    if v.returncode != 0:
        return v.returncode, _codes(v), "validate"
    seed_store(store, campaign)
    out = Path(tempfile.mkdtemp(prefix="gallery-probe-build-"))
    try:
        b = parallel.run(
            [
                str(delvec),
                "build",
                str(campaign),
                "-o",
                str(out / "delve"),
                "--prefabs",
                str(prefabs),
                "--json",
            ],
            kind="delvec build",
            env=env,
        )
        if b.returncode == 0 and code and code in gallery_domain.trial_codes(out / "delve"):
            return 0, [code], TRIAL
        return b.returncode, _codes(b), "build"
    finally:
        shutil.rmtree(out, ignore_errors=True)


# The probe contract has exactly two kinds and no third (§3). They are named
# here so that every site — this tool, its tests, the report — spells them once.
EXEMPTION = "exemption"
DEMONSTRATION = "demonstration"
# A trial probe is no third kind of the coverage contract: it discharges
# nothing, like a demonstration, and the phase that judged it is `delvec trial`
# in the `gallery trials` job. This is the phase name `run_probe` returns.
TRIAL = "trial"


def probe_kind(name: str, manifest: dict) -> tuple[str, str, list[str], str]:
    """What a probe manifest DECLARES: its kind, code, claimed units and reason.

    This is a function rather than six lines inside `main` because the contract
    had **two authorities and they drifted**. When the demonstration kind landed
    here, `tools/tests/test_gallery_coverage.py` went on asserting that every
    probe claims at least one unit — a rule this tool had stopped implementing —
    and the red that produced was the test, not the gallery. A test that DRIVES
    this function cannot restate the contract wrongly, because there is nothing
    left to restate.

    The kind follows from what the manifest claims: units means **exemption**,
    no units means **refusal demonstration**. That is a choice the author makes
    by writing an empty list, which is the shape CLAUDE.md warns about — an
    opt-out with several kinds is only as strong as the weakest. What answers it
    is not this function but `probe_discharges`: the weaker kind grants NOTHING,
    so the disjunction's weak branch buys an author no coverage. See there.
    """
    code = manifest.get("code") or ""
    if not code.startswith("DW"):
        die(
            f"probe `{name}` must name the `DW` code it is refused with "
            f"(got {code!r}). An exemption is only as good as the diagnostic it "
            "names, and a demonstration is only the re-run of a named refusal."
        )
    why = manifest.get("why") or ""
    if not why:
        die(
            f"probe `{name}` carries no `why`. A probe is the clearest thing a "
            "creator can read to learn what this engine checks, and one that "
            "cannot say what it tries renders an empty row in the index."
        )
    claimed = manifest.get("units") or []
    return (EXEMPTION if claimed else DEMONSTRATION), code, claimed, why


def probe_patch(name: str, manifest: dict) -> list[dict]:
    """The edits a probe DECLARES over the primary, checked for shape before they run.

    A probe is the primary plus one declared edit, so this is where a reader
    learns what the probe perturbs and this is what the machine applies — the
    same object, which is the point. `gallery_domain.apply_patch` refuses an edit
    that does not APPLY; what is refused here is an edit nobody could read: a
    verb that is not one of the three, an edit that names no document, a pointer
    that is not one.

    Shape and application are separated because they fail at different moments
    and a reader needs to be told which happened. A malformed `op` is an author
    typing; a pointer the primary no longer holds is the gallery having moved
    under a probe that was correct when it was written, and that second one is
    the drift this whole mechanism exists to make loud.
    """
    ops = manifest.get("patch") or []
    if not isinstance(ops, list):
        die(f"probe `{name}` has a `patch` that is not a list of edits")
    for i, op in enumerate(ops):
        if not isinstance(op, dict):
            die(f"probe `{name}` patch[{i}] is not an edit object")
        verb, doc, path = op.get("op"), op.get("doc"), op.get("path")
        if verb not in gallery_domain.PATCH_OPS:
            die(
                f"probe `{name}` patch[{i}] declares `{verb!r}`, which is not one of "
                f"{', '.join(gallery_domain.PATCH_OPS)}"
            )
        if not doc or not isinstance(doc, str):
            die(
                f"probe `{name}` patch[{i}] names no `doc`. An edit belongs to one "
                "document of the primary, and which one is not inferable from a pointer"
            )
        if gallery_domain.is_content_file(doc):
            # A file under `content/` is edited whole (spec-0144 §11): its text
            # is the value, and no pointer reaches into a function.
            if path is not None:
                die(f"probe `{name}` patch[{i}] edits the file `{doc}` and carries a `path`")
            if verb in ("add", "replace") and not isinstance(op.get("value"), str):
                die(f"probe `{name}` patch[{i}] is an `{verb}` of `{doc}` with no text `value`")
            continue
        if not isinstance(path, str) or not path.startswith("/"):
            die(
                f"probe `{name}` patch[{i}] has `path` {path!r}, which is not a JSON "
                "pointer (RFC 6901 pointers start with `/`)"
            )
        if verb in ("add", "replace") and "value" not in op:
            die(f"probe `{name}` patch[{i}] is an `{verb}` at `{path}` with no `value`")
    return ops


def _signal_name(n: int) -> str:
    try:
        return signal.Signals(n).name
    except ValueError:
        return "an unnamed signal"


def assert_refused(
    name: str, kind: str, code: str, rc: int, codes: list[str], phase: str
) -> None:
    """The obligation BOTH kinds carry: refused, and refused with the code named.

    This is the vacuity-mode-6 hardening and it is where it lives for every
    probe. The defect the coverage gate exists to catch is a unit nothing has
    ever written; an unwritten unit produces silence, never a refusal, so it
    cannot supply what either kind of probe is asked for here.

    `phase` is the phase that produced the verdict — see [`run_probe`]. It is
    named in the refusal so an accepted probe says which phases looked, rather
    than naming one and leaving the reader to assume it was the only one.
    """
    if rc != 0 and rc not in REFUSAL_STATUSES:
        how = (
            f"was killed by signal {-rc} ({_signal_name(-rc)})"
            if rc < 0
            else f"exited {rc}, which is no refusal status of the engine"
        )
        die(
            f"probe `{name}`: `delvec {phase}` {how}, so it returned NO VERDICT. A run that "
            "dies is not a refusal, whatever it printed before it died; SIGKILL is what the "
            "kernel's out-of-memory killer sends. The probe is unjudged, never passed."
        )
    if rc == 0:
        die(
            f"probe `{name}` was ACCEPTED by `delvec validate` AND by "
            f"`delvec build` (and by `delvec detail`, where it carries a program). A probe is a "
            "refusal's whole proof: it must be refused. "
            + (
                "An accepted exemption probe proves its units are writable — "
                "which makes it a missing element, not an exemption."
                if kind == EXEMPTION
                else "An accepted demonstration proves the engine no longer "
                f"refuses what `{code}` says it refuses."
            )
        )
    if code not in codes:
        die(
            f"probe `{name}` was refused by `delvec {phase}` (exit {rc}, a "
            f"{REFUSAL_STATUSES[rc]} failure), but not with `{code}` "
            f"(got {sorted(set(codes)) or 'no machine-readable code'}). A probe "
            "refused for an unrelated reason proves nothing about the rule it "
            "names."
        )


def assert_trial_probe(name: str, kind: str, code: str, trial) -> None:
    """A probe the build accepts and whose code its own trial plan names.

    It is held to the shape `check-gallery-trials.py` judges it by: a `trial`
    naming the arm (and the step, or `null`) its trial is red at, and no unit
    claimed — a verdict on a running server proves no unit unwritable.
    """
    if kind != DEMONSTRATION:
        die(
            f"probe `{name}` is a trial probe (`{code}` is a verdict of `delvec trial`) and "
            "claims units. A trial judges a play on a running server, which proves no unit "
            "unwritable: claim none"
        )
    if not isinstance(trial, dict) or not isinstance(trial.get("arm"), str) or "step" not in trial:
        die(
            f"probe `{name}` is a trial probe (`{code}` is a verdict of `delvec trial`, and the "
            "build accepts it) and declares no `trial: {arm, step}`: the `gallery trials` job "
            "holds it to the arm and the step its trial is red at, and has nothing to hold"
        )


def probe_discharges(
    name: str, kind: str, code: str, claimed: list[str], why: str, units: dict, bound: dict
) -> dict[str, dict]:
    """What this probe takes OFF the coverage requirement — the discharge half.

    **A demonstration discharges nothing**, and that single fact is what makes
    the author's choice of kind safe rather than an escape hatch. Some rules are
    about a *combination* of surfaces each of which is perfectly writable
    (`DW0839`), so there is no unit for such a probe to exempt; the alternative
    would be to force it to claim a unit the domain already binds, which the
    `already binds` refusal below correctly forbids.

    The verdict only ever subtracts this function's return value, so an author
    who empties `units` moves a unit from *discharged* back to *unaccounted* —
    never the other way. The two refusals below exist to keep a CLAIM honest,
    not to guard coverage: a claim on a non-unit subtracts nothing from the unit
    set anyway, and a claim on an already-bound unit subtracts something already
    accounted for. Dropping such a claim is therefore the honest repair, and it
    buys the author no coverage in either case.
    """
    if kind == DEMONSTRATION:
        return {}
    out: dict[str, dict] = {}
    for unit in claimed:
        if unit not in units:
            die(f"probe `{name}` claims `{unit}`, which is not a unit")
        if unit in bound:
            die(
                f"probe `{name}` claims `{unit}`, which the domain already "
                "binds. A unit that is written and compiles needs no exemption."
            )
        out[unit] = {"probe": name, "code": code, "why": why}
    return out


def prepare_probe(pd: Path, tmp: Path) -> dict:
    """One probe's declaration read and checked, and its point materialised.

    Everything here is cheap and runs in the walk's order; only the engine run
    that follows is spread across the pool. Each probe is materialised into a
    directory named for it under `tmp`, so no two probes share a path.
    """
    manifest_path = pd / "probe.json"
    if not manifest_path.is_file():
        die(f"probe `{pd.name}` has no `probe.json`")
    manifest = json.loads(manifest_path.read_text())
    kind, code, claimed, why = probe_kind(pd.name, manifest)
    ops = probe_patch(pd.name, manifest)
    own = sum(
        1 for f in pd.rglob("*") if f.is_file() and f.name not in gallery_domain.POINT_MANIFESTS
    )
    if not ops and not own:
        die(
            f"probe `{pd.name}` declares no edit and ships no document of its own, so "
            "it materialises the primary UNCHANGED. It is then refused — or not — by "
            "whatever the primary does, and it demonstrates nothing about "
            f"`{code}`. A probe is the primary plus a declared edit."
        )
    dest = tmp / pd.name
    materialise_point("probe", pd, dest)
    return {
        "name": pd.name,
        "kind": kind,
        "code": code,
        "claimed": claimed,
        "why": why,
        "ops": ops,
        "own": own,
        "dest": dest,
        "trial": manifest.get("trial"),
    }


def parse_shard(text: str) -> tuple[int, int]:
    """`K/N` read as one shard of N, refused unless 1 <= K <= N."""
    try:
        k, n = (int(x) for x in text.split("/"))
    except ValueError:
        die(f"--shard `{text}` is not `K/N`")
    if not (n >= 1 and 1 <= k <= n):
        die(f"--shard `{text}`: K must be 1..N and N at least 1")
    return k, n


def shard_of(probe_dirs: list[Path], k: int, n: int) -> list[Path]:
    """The probes shard K of N examines: every Nth of the sorted listing, from K-1.

    The one partition rule; the shards and the aggregate both ask it.
    """
    return [pd for i, pd in enumerate(probe_dirs) if i % n == k - 1]


def probe_digest(pd: Path) -> str:
    """A canonical hash of a probe's committed files (relative path and bytes)."""
    h = hashlib.sha256()
    for f in sorted(x for x in pd.rglob("*") if x.is_file()):
        h.update(f.relative_to(pd).as_posix().encode() + b"\0")
        h.update(f.read_bytes())
        h.update(b"\0")
    return h.hexdigest()


def read_shard_reports(rdir: Path, probe_dirs: list[Path]) -> list[dict]:
    """Every probe record the shards examined, in the listing's order.

    Refuses a set of reports that does not together examine every probe in this
    checkout exactly once: a missing, duplicated or empty shard, a shard that
    examined a different partition than the rule gives it, or a probe whose
    committed files differ from the ones the shard examined.
    """
    files = sorted(rdir.glob("*.json")) if rdir.is_dir() else []
    if not files:
        die(f"--shard-reports `{rdir}` holds no shard report: the aggregate examined nothing")
    reports = [json.loads(f.read_text()) for f in files]
    ns = {r.get("of") for r in reports}
    if len(ns) != 1:
        die(f"the shard reports declare different shard counts: {sorted(map(str, ns))}")
    n = ns.pop()
    ks = sorted(r.get("shard") for r in reports)
    if ks != list(range(1, n + 1)):
        die(
            f"the shard reports hold shards {ks}, not each of 1..{n} exactly once: a "
            "missing shard is a set of probes nothing examined"
        )
    by_name = {pd.name: pd for pd in probe_dirs}
    records: dict[str, dict] = {}
    for r in sorted(reports, key=lambda r: r["shard"]):
        k = r["shard"]
        examined = [p["name"] for p in r.get("probes") or []]
        if not examined:
            die(f"shard {k} of {n} examined ZERO probes: a shard that binds nothing is not a pass")
        expected = [pd.name for pd in shard_of(probe_dirs, k, n)]
        if examined != expected:
            missing = sorted(set(expected) - set(examined))
            extra = sorted(set(examined) - set(expected))
            die(
                f"shard {k} of {n} examined {len(examined)} probe(s) where its partition of "
                f"this checkout's {len(probe_dirs)} holds {len(expected)} "
                f"(not examined: {missing[:5]}; not in its partition: {extra[:5]})"
            )
        for p in r["probes"]:
            got = probe_digest(by_name[p["name"]])
            if p.get("digest") != got:
                die(
                    f"probe `{p['name']}` was examined by shard {k} of {n} at files hashing "
                    f"{p.get('digest')}, and this checkout's hash {got}"
                )
            records[p["name"]] = p
    if sorted(records) != sorted(by_name):
        die("the shard reports together do not examine every probe of this checkout")
    print(
        f"shard reports: {n} shard(s), {len(records)} of {len(probe_dirs)} probe(s) "
        f"examined, per shard {[len(r['probes']) for r in sorted(reports, key=lambda r: r['shard'])]}."
    )
    return [records[pd.name] for pd in probe_dirs]


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--delvec", help="the delvec whose schema export defines the units")
    ap.add_argument(
        "--prefabs",
        required=True,
        help="the generated prefab directory (spec-0039 §6: built, never committed)",
    )
    ap.add_argument(
        "--build-out",
        help="a `delvec build` output tree of the gallery; its `validation/*.json` "
        "binding ledgers are carried into the report and a zero binding on "
        "machinery the gallery writes is a red (spec-0039 criterion 6)",
    )
    ap.add_argument("--report", help="write the machine report here (JSON)")
    ap.add_argument("--index", help="write the reader-facing element index here (Markdown)")
    ap.add_argument(
        "--shard",
        help="`K/N`: run only shard K of N of the probes, write `--shard-report`, state no verdict",
    )
    ap.add_argument("--shard-report", help="with --shard: write the shard's probe records here (JSON)")
    ap.add_argument(
        "--shard-reports",
        help="a directory of every shard's report: run no probe, aggregate them and state the verdict",
    )
    args = ap.parse_args()
    if args.shard and args.shard_reports:
        die("--shard runs one shard and --shard-reports aggregates them all: name one")
    if args.shard and not args.shard_report:
        die("--shard names no --shard-report: a shard whose records nobody reads examined nothing")
    shard = parse_shard(args.shard) if args.shard else None

    delvec = resolve_delvec(args.delvec, repo=REPO, caller="check-gallery-coverage")
    prefabs = Path(args.prefabs)
    if not prefabs.is_dir():
        die(
            f"--prefabs `{prefabs}` is not a directory. The gallery's pieces are "
            "GENERATED (spec-0039 §6) — run "
            "`python3 tools/ci/gallery-prefabs.py --out <dir>` first: it runs the generator "
            "and `delvec detail --all` over the site-plan point (spec-0058)."
        )

    export = schema_export(delvec)
    enumerator = Enumerator(export)
    units = enumerator.run()

    # Vacuity guard on the gate itself (§3): zero units means the export moved
    # or emptied, and every assertion below is then universally quantified over
    # nothing and passes.
    if not units:
        die(
            "the schema export enumerated ZERO surface units. Nothing below "
            "examined anything, so a green here would mean nothing. Either "
            "`delvec schema --stage all` changed shape or the walk stopped "
            "matching it."
        )

    primary_docs = load_stage_docs(GALLERY, export)
    if not primary_docs:
        die(f"the gallery at `{GALLERY}` holds no stage documents")
    docs_walked = sum(len(d) for d in primary_docs.values())

    primary = bind(enumerator, export, primary_docs, "primary")
    bound: dict[str, list[str]] = {k: list(v) for k, v in primary.bound.items()}

    # A stage the compiler states in a build's ledger rather than in a stage
    # document (`content`, spec-0144 §11): bound from the primary's build. A
    # shard states no verdict and binds nothing, so it needs no build.
    ledgered = ledger_stages(export)
    if ledgered and not shard:
        if not args.build_out:
            die(
                f"the export's stage(s) {', '.join(f'`{s}`' for s in sorted(ledgered))} are "
                "bound from a build of the gallery, which the compiler states in its ledger: "
                "pass `--build-out` with a `delvec build` of the gallery's primary"
            )
        ledger_docs = {
            stage: [ledger_document(Path(args.build_out), file, pointer)]
            for stage, (file, pointer) in ledgered.items()
        }
        from_build = bind(enumerator, export, ledger_docs, "build")
        for k, v in from_build.bound.items():
            bound.setdefault(k, []).extend(v)
        docs_walked += len(ledger_docs)

    # ---------------------------------------------------------------- overlays
    overlay_rows = []
    overlays_dir = GALLERY / "overlays"
    tmp = Path(tempfile.mkdtemp(prefix="gallery-domain-"))
    try:
        for od in sorted(p for p in overlays_dir.iterdir() if p.is_dir()) if overlays_dir.is_dir() else []:
            manifest_path = od / "overlay.json"
            if not manifest_path.is_file():
                die(f"overlay `{od.name}` has no `overlay.json` declaring what it binds")
            manifest = json.loads(manifest_path.read_text())
            declared = manifest.get("binds") or []
            if not declared:
                die(
                    f"overlay `{od.name}` declares an EMPTY `binds` set. An overlay "
                    "exists to reach a unit the primary cannot (§3); one that "
                    "claims nothing is the redundant overlay the rule forbids."
                )
            dest = tmp / od.name
            materialise_point("overlay", od, dest)
            ov = bind(enumerator, export, load_stage_docs(dest, export), f"overlay:{od.name}")
            for unit in declared:
                if unit not in units:
                    die(f"overlay `{od.name}` declares `{unit}`, which is not a unit")
                if unit not in ov.bound:
                    die(
                        f"overlay `{od.name}` declares it binds `{unit}` and does "
                        "not. The declaration is the overlay's whole reason to "
                        "exist; an unbacked one is a gate that binds to nothing."
                    )
                if unit in primary.bound:
                    die(
                        f"overlay `{od.name}` declares `{unit}`, which the PRIMARY "
                        "already binds. A redundant overlay is a red (§3) — it is "
                        "what stops the overlay set growing by reflex."
                    )
            for k, v in ov.bound.items():
                bound.setdefault(k, []).extend(v)
            overlay_rows.append(
                {"id": od.name, "binds": sorted(declared), "note": manifest.get("note", "")}
            )
    finally:
        shutil.rmtree(tmp, ignore_errors=True)

    # ------------------------------------------------------------------ probes
    refusal: dict[str, dict] = {}
    # Probes that name no unit: refused, re-run, and discharging nothing.
    demonstrations: dict[str, dict] = {}
    probes_dir = GALLERY / "probes"
    probes_examined = 0
    probes_patched = 0
    paths_touched = 0
    own_documents = 0
    probe_dirs = (
        sorted(p for p in probes_dir.iterdir() if p.is_dir()) if probes_dir.is_dir() else []
    )
    selected = shard_of(probe_dirs, *shard) if shard else probe_dirs
    if shard and not selected:
        die(
            f"shard {shard[0]} of {shard[1]} holds ZERO of the {len(probe_dirs)} probe(s): "
            "a shard that examines nothing is not a pass"
        )
    examined_records: list[dict] = []
    tmp = Path(tempfile.mkdtemp(prefix="gallery-probes-"))
    try:
        # Three passes, so the probes' engine runs — all the time this gate
        # takes — happen concurrently while everything it SAYS is said in the
        # serial order. First, in order, each probe's declaration is read and
        # its point materialised into a directory of its own; a refusal there is
        # held, with what it printed, and nothing after it is prepared, because
        # the serial walk would never have reached it. Second, every prepared
        # probe runs through the engine on the shared pool
        # (`tools/lib/parallel.py`), each with its own scratch and build
        # directories. Third, in order, each probe's verdict is judged exactly
        # as the serial loop judged it, and a held refusal is replayed at its
        # place — so the first refusal, the exit status and every printed line
        # are the serial run's.
        prepared: list[tuple] = []
        held: tuple[str, int] | None = None
        for pd in [] if args.shard_reports else selected:
            said = io.StringIO()
            try:
                with contextlib.redirect_stderr(said):
                    prepared.append(prepare_probe(pd, tmp))
            except SystemExit as e:
                held = (said.getvalue(), e.code)
                break
        cache = tmp / "reach-cache"
        store = PrimaryStore(delvec, prefabs, tmp, cache) if prepared else None
        runs = parallel.ordered(
            lambda p: run_probe(delvec, p["dest"], prefabs, cache, p["code"], store), prepared
        )
        with contextlib.closing(runs):
            for p, outcome in zip(prepared, runs):
                probes_examined += 1
                probes_patched += 1 if p["ops"] else 0
                paths_touched += len(p["ops"])
                own_documents += p["own"]
                try:
                    rc, codes, phase = outcome.get()
                except ProbeRefusal as e:
                    die(str(e))
                name, kind, code = p["name"], p["kind"], p["code"]
                if phase == TRIAL:
                    assert_trial_probe(name, kind, code, p["trial"])
                else:
                    assert_refused(name, kind, code, rc, codes, phase)
                    if p["trial"] is not None:
                        die(
                            f"probe `{name}` declares `trial`, and `delvec {phase}` refused it: "
                            "a trial probe is accepted by the build and judged by `delvec "
                            "trial`. Take `trial` out, or make the edit one the build accepts"
                        )
                counts = store_counts(p["dest"])
                examined_records.append(
                    {
                        "kept": counts[0] if counts else None,
                        "checks": counts[1] if counts else None,
                        "name": name,
                        "kind": kind,
                        "code": code,
                        "claimed": p["claimed"],
                        "why": p["why"],
                        "phase": phase,
                        "ops": len(p["ops"]),
                        "own": p["own"],
                        "digest": probe_digest(probes_dir / name),
                    }
                )
        if store is not None:
            primary = store.get()
            if primary is not None:
                print(
                    f"primary store: {len(list(primary.glob('*.proof')))} proof file(s) from the "
                    "primary's cold build, read by every probe build."
                )
        if held is not None:
            sys.stderr.write(held[0])
            raise SystemExit(held[1])
    finally:
        shutil.rmtree(tmp, ignore_errors=True)

    if shard:
        k, n = shard
        Path(args.shard_report).write_text(
            json.dumps(
                {"shard": k, "of": n, "probes_listed": len(probe_dirs), "probes": examined_records},
                indent=2,
                sort_keys=True,
            )
            + "\n"
        )
        print(store_line(examined_records))
        print(
            f"gallery coverage shard {k} of {n}: {len(examined_records)} of "
            f"{len(probe_dirs)} probe(s) examined and refused with the code each names; "
            "the verdict is the aggregate's."
        )
        print(parallel.admission().line())
        return 0

    if args.shard_reports:
        examined_records = read_shard_reports(Path(args.shard_reports), probe_dirs)
        probes_examined = len(examined_records)
        probes_patched = sum(1 for r in examined_records if r["ops"])
        paths_touched = sum(r["ops"] for r in examined_records)
        own_documents = sum(r["own"] for r in examined_records)

    # One discharge rule for the whole run and the aggregate: each examined
    # probe's record, in the listing's order.
    for r in examined_records:
        if r["kind"] == DEMONSTRATION:
            demonstrations[r["name"]] = {"code": r["code"], "why": r["why"], "phase": r["phase"]}
        refusal.update(
            probe_discharges(r["name"], r["kind"], r["code"], r["claimed"], r["why"], units, bound)
        )

    # ----------------------------------------------------------------- verdict
    bound_ids = {u for u in bound if u in units}
    proven = set(refusal)
    unaccounted = sorted(set(units) - bound_ids - proven)

    print(
        f"gallery coverage: {len(units)} unit(s) enumerated, {len(bound_ids)} bound, "
        f"{len(proven)} refusal-proven, {len(unaccounted)} in NEITHER state."
    )
    if demonstrations:
        print(
            f"refusal demonstrations: {len(demonstrations)} probe(s) refused with the code "
            f"they name and discharging no unit ({', '.join(sorted(demonstrations))})."
        )
    record_text, _ = record_line(export, units, bound_ids, proven)
    if record_text:
        print(record_text)
    print(
        f"binding domain: {docs_walked} primary document(s) (stage documents and records), "
        f"{len(overlay_rows)} overlay(s), {len(refusal)} unit(s) behind "
        f"{len({r['probe'] for r in refusal.values()})} probe(s)."
    )
    print(
        f"probe patches: {probes_examined} probe(s) examined, {probes_patched} carrying a "
        f"declared edit over the primary, {paths_touched} JSON path(s) touched, "
        f"{own_documents} document(s) of their own the primary does not hold."
    )
    if probes_examined and not args.shard_reports:
        print(parallel.admission().line())
    if probes_examined:
        print(store_line(examined_records))
        built = [r for r in examined_records if r.get("checks")]
        if built and not sum(r["kept"] for r in built):
            die(
                f"the {len(built)} probe build(s) kept ZERO checks from the primary's store: a "
                "store no probe read is not a pass (spec-0151 §10)"
            )

    # ------------------------------------------- compiler-stated bindings (§8.6)
    ledgers, zero_bindings = read_build_ledgers(Path(args.build_out)) if args.build_out else ({}, [])
    if ledgers:
        print(
            f"compiler-stated bindings: {len(ledgers)} ledger(s) read from the "
            f"gallery's build, {len(zero_bindings)} reporting a ZERO binding."
        )
        loops = ledgers.get("loop-gate.json")
        if isinstance(loops, dict):
            rows = loops.get("rows") or []
            print(
                f"loop ledger: {loops.get('loops', 0)} loop(s), "
                f"{sum(len(r.get('exercise') or []) for r in rows)} exercise step(s), "
                f"{sum(r.get('visible', 0) for r in rows)} visible cell(s) compared."
            )

    report = {
        "compiler_bindings": ledgers,
        "compiler_zero_bindings": zero_bindings,
        "units_total": len(units),
        "units_bound": len(bound_ids),
        "units_refusal_proven": len(proven),
        "units_unaccounted": len(unaccounted),
        "unaccounted": unaccounted,
        "overlays": overlay_rows,
        "refusal_proven": {k: refusal[k] for k in sorted(refusal)},
        "primary_documents": docs_walked,
        "probes_examined": probes_examined,
        "probes_with_a_patch": probes_patched,
        "probe_patch_paths": paths_touched,
        "probe_own_documents": own_documents,
    }
    if args.report:
        Path(args.report).write_text(json.dumps(report, indent=2, sort_keys=True) + "\n")
    if args.index:
        write_index(
            Path(args.index),
            units,
            bound,
            refusal,
            overlay_rows,
            unaccounted,
            demonstrations,
        )

    if unaccounted:
        print(
            "\nThese units are neither written anywhere in the gallery nor proven "
            "to be refused. Each is a surface nothing has compiled end to end:",
            file=sys.stderr,
        )
        for u in unaccounted:
            doc = units[u].doc
            print(f"  {u}" + (f" — {doc}" if doc else ""), file=sys.stderr)
        print(
            "\nDischarge each by writing it into the gallery (an element, or one "
            "field line), or — only when the compiler really refuses it — by a "
            "probe under `gallery/probes/` naming the code. A prose justification "
            "is not an exemption here (spec-0039 §3).",
            file=sys.stderr,
        )
        return 1

    if zero_bindings:
        # `read_build_ledgers` has always said "the caller reds on the ones the
        # gallery writes", and the caller did not: the list was computed,
        # printed in the summary line, written into the report — and never
        # gated. A verdict nothing acts on is the UNRUN shape wearing a
        # measurement's clothes, and it is worse than an absent check, because
        # the printed count reads as a check that ran. Every ledger the gallery
        # emits binds today (7 of 7 non-zero), so this reds on drift and on
        # nothing else.
        print(
            "\nThese compiler-stated bindings are ZERO on a campaign that "
            "declares everything, so each is a proof that has stopped reaching "
            "what the gallery plainly writes — vacuous, not a pass:",
            file=sys.stderr,
        )
        for z in zero_bindings:
            print(f"  {z}", file=sys.stderr)
        print(
            "\nFix the check that stopped binding. A ledger whose count is "
            "honestly zero here means the gallery no longer writes that "
            "machinery, which is itself the finding.",
            file=sys.stderr,
        )
        return 1
    return 0


def signal_zeroes(doc: dict) -> list[str]:
    """The arms of `validation/signal.json` that bound nothing (spec-0146 §10)."""
    out: list[str] = []
    counts = {
        "readers_judged": doc.get("readers_judged"),
        "reading_above": doc.get("reading_above"),
        "relays_at_rest": doc.get("relays_at_rest"),
        "origins (entries + other origins)": (doc.get("entries") or 0) + (doc.get("origins") or 0),
        "gate_cells": doc.get("gate_cells"),
    }
    for k, v in counts.items():
        if not v:
            out.append(f"signal.json: `{k}` is 0")
    if doc.get("readers_judged") != doc.get("readers"):
        out.append(
            f"signal.json: {doc.get('readers_judged')} reader(s) judged of {doc.get('readers')} "
            "that may hold one"
        )
    return out


def read_build_ledgers(out: Path) -> tuple[dict, list[str]]:
    """The build's own binding ledgers, and which of them bound to nothing.

    Criterion 6: *a zero binding on machinery the gallery writes is a red.* The
    qualifier is doing the work. A campaign that fields no traps has no trap
    payloads, and `press-bodies.json` reporting `examined: 0` there is an honest
    measurement, not a failure — CLAUDE.md's own worked example says so. What is
    a failure is a zero on a proof over machinery **this** campaign declares,
    because the gallery declares everything: a zero there means the proof stopped
    reaching what the document plainly writes.

    So the zeroes are reported by name, and the caller reds on them.
    `effect-roots.json` is the sharpest of them: the gallery binds all eight
    roots, where the largest shipped campaign binds three.
    """
    vdir = out / "validation"
    if not vdir.is_dir():
        die(f"`{out}` is not a delvec build output tree (no `validation/`)")
    ledgers: dict = {}
    zeroes: list[str] = []
    for f in sorted(vdir.glob("*.json")):
        try:
            doc = json.loads(f.read_text())
        except json.JSONDecodeError:
            die(f"`{f}` is not readable JSON — a binding ledger nobody can read is not one")
        ledgers[f.name] = doc
        if not isinstance(doc, dict):
            continue
        if doc.get("unbound") is True:
            zeroes.append(f"{f.name}: {doc.get('reason') or doc.get('unbound_reason') or 'unbound'}")
        # `withheld` is `furniture-gate.json`'s (spec-0065 §4.3): the gallery
        # lays a table across a walk, so a furniture exclusion that withholds no
        # standable cell has stopped binding even while a region is still placed.
        for k in ("examined", "bundles", "gates_examined", "pieces_examined", "withheld"):
            if doc.get(k) == 0:
                zeroes.append(f"{f.name}: `{k}` is 0")
        for root in doc.get("unbound_roots") or []:
            zeroes.append(f"{f.name}: no bundle at root `{root}`")
        # spec-0083 §8: the gallery binds a link and a gather, so either column of
        # the teleport ledger's partition reading zero is a proof that stopped
        # reaching what the document writes.
        teleports = doc.get("teleports") if f.name == "teleport-gate.json" else None
        if isinstance(teleports, dict):
            for k in ("links", "gathers"):
                if teleports.get(k) == 0:
                    zeroes.append(f"{f.name}: `teleports.{k}` is 0")
        # spec-0086 §8: the gallery binds a loop on its critical path, so a loop
        # ledger reading zero loops, zero eyes, zero visible cells or no exercise
        # step is a proof that stopped reaching what the document writes.
        if f.name == "loop-gate.json":
            if not doc.get("loops"):
                zeroes.append(f"{f.name}: `loops` is 0")
            for row in doc.get("rows") or []:
                for k in ("eyes", "visible", "slab_cells", "configurations"):
                    if row.get(k) == 0:
                        zeroes.append(f"{f.name}: `{row.get('id')}.{k}` is 0")
                if not row.get("exercise"):
                    zeroes.append(f"{f.name}: `{row.get('id')}` has no exercise step")
        # The gallery writes world edits, so its world is built in steps across
        # ticks; a chain ledger counting no step is a world build that stopped
        # being emitted, or a measure that stopped seeing it.
        if f.name == "chain-length.json" and not doc.get("steps"):
            zeroes.append(f"{f.name}: `steps` is 0")
        # spec-0018: the gallery declares an AND-join and a `carrier: one` give,
        # so a party ledger binding neither a `party_join` template nor a
        # two-player carrier template is a check that stopped reaching them.
        if f.name == "party-division.json":
            for k in ("and_joins_bound", "carrier_one_judged"):
                if not doc.get(k):
                    zeroes.append(f"{f.name}: `{k}` is 0")
    # …and a path that exercises a loop with no loop ledger beside it is a build
    # that crossed a slab nothing judged.
    path = out / "critical-path.json"
    steps = (json.loads(path.read_text()).get("steps") or []) if path.is_file() else []
    if "loop-gate.json" not in ledgers:
        if any(isinstance(st, dict) and st.get("action") == "loop" for st in steps):
            zeroes.append(
                "loop-gate.json: absent beside a critical path that exercises a loop — the "
                "slab it crosses was never judged"
            )
    # …and a build that emitted a PackTest suite with no party ledger beside it
    # stated nothing about the AND-joins and carriers that suite was owed.
    if "party-division.json" not in ledgers and (out / "packtest-datapack").is_dir():
        zeroes.append(
            "party-division.json: absent beside a PackTest suite — the party-division "
            "checks stated no binding"
        )
    # …and a path that performs a trigger with no DW1044 ledger beside it is a
    # build whose walked-past proof was never written. Its zero — no trigger
    # judged — is the generic `examined` row above: `threshold-gate.json` states
    # `judged` also as `examined`.
    if "threshold-gate.json" not in ledgers:
        # Format 23 (spec-0150 §5): a trigger the path performs is a `perform`
        # step of the verb `trigger`.
        if any(
            isinstance(st, dict)
            and (
                st.get("action") == "trigger"
                or (st.get("action") == "perform" and (st.get("of") or {}).get("verb") == "trigger")
            )
            for st in steps
        ):
            zeroes.append(
                "threshold-gate.json: absent beside a critical path that performs a trigger — "
                "no walk to the step that needs one was judged (DW1044)"
            )
    # …and the signal rule (DW1047, spec-0146 §10): the gallery binds each arm
    # of it — a reader judged, a reader that reads the cell above, a relay at
    # rest, an origin (an entry or another), a shut gate's cell — so any of
    # those reading zero, or a reader left unjudged, is a rule that stopped
    # reaching what the document writes. Every build that assembles a world
    # writes the ledger beside its cost ledger, so its absence there is the
    # same zero.
    signal = ledgers.get("signal.json")
    if signal is None and "resource-cost.json" in ledgers:
        zeroes.append(
            "signal.json: absent — no reader of the assembled world was judged against an "
            "origin (DW1047)"
        )
    elif isinstance(signal, dict):
        zeroes.extend(signal_zeroes(signal))
    # …and a path that proves an objective with no act ledger beside it is a
    # build whose titles nothing read (spec-0114 §9.6). Its zero — titles
    # present, none judged — is the generic `examined` row above:
    # `act-gate.json` states `judged` also as `examined`.
    if "act-gate.json" not in ledgers and any(
        isinstance(st, dict) and st.get("objective") for st in steps
    ):
        zeroes.append(
            "act-gate.json: absent — no objective title of this build was read against "
            "the act its completion performs (DW1045)"
        )
    return ledgers, zeroes


def write_index(
    path: Path,
    units: dict,
    bound: dict[str, list[str]],
    refusal: dict[str, dict],
    overlays: list[dict],
    unaccounted: list[str],
    demonstrations: dict[str, dict] | None = None,
) -> None:
    """The reader-facing half: element → surface, and surface → element.

    Written for a creator asking "what can this engine build, and what does it
    check", not for the gate. The gate reads the JSON report.
    """
    lines = [
        "# What the gallery covers",
        "",
        "Generated by `tools/ci/check-gallery-coverage.py --index`. Every row is a",
        "surface the DSL declares and the place the gallery writes it.",
        "",
        f"- **{len(units)}** surface units declared by `delvec schema --stage all`",
        f"- **{len(bound)}** written in the gallery",
        f"- **{len(refusal)}** proven by a refusal the engine really performs",
        f"- **{len(unaccounted)}** in neither state",
        "",
    ]
    if refusal:
        lines += [
            "## What the engine refuses",
            "",
            "Each row is a thing a creator might reasonably try to write, and the",
            "diagnostic that stops them. The probe under `gallery/probes/` is a",
            "committed document that really is refused — run it yourself.",
            "",
            "| Surface | Code | Why |",
            "| --- | --- | --- |",
        ]
        for unit in sorted(refusal):
            r = refusal[unit]
            lines.append(f"| `{unit}` | `{r['code']}` | {r['why']} |")
        lines.append("")
    if demonstrations:
        lines += [
            "## What the engine refuses to COMBINE",
            "",
            "Some rules are not about a surface at all — both halves are perfectly",
            "writable, and what the engine says no to is holding them at once. Such",
            "a probe discharges no unit; it exists so the refusal is re-run rather",
            "than remembered.",
            "",
            "| Probe | Code | Refused by | Why |",
            "| --- | --- | --- | --- |",
        ]
        for name in sorted(demonstrations):
            d = demonstrations[name]
            phase = d.get("phase", "validate")
            lines.append(f"| `{name}` | `{d['code']}` | `delvec {phase}` | {d['why']} |")
        lines.append("")
    if overlays:
        lines += [
            "## Parameter points",
            "",
            "Some settings are mutually exclusive within one world, so the gallery",
            "carries them as overlays — the same campaign at another parameter",
            "point, never a second gallery.",
            "",
            "| Overlay | Reaches | Why |",
            "| --- | --- | --- |",
        ]
        for o in overlays:
            lines.append(
                f"| `{o['id']}` | {', '.join(f'`{u}`' for u in o['binds'])} | {o['note']} |"
            )
        lines.append("")
    lines += ["## Every surface, and where it is written", "", "| Surface | Written at |", "| --- | --- |"]
    for uid in sorted(units):
        if uid in refusal:
            where = f"refused — `{refusal[uid]['code']}` (probe `{refusal[uid]['probe']}`)"
        elif uid in bound:
            sites = bound[uid]
            where = f"`{sites[0]}`" + (f" (+{len(sites) - 1} more)" if len(sites) > 1 else "")
        else:
            where = "**nowhere**"
        lines.append(f"| `{uid}` | {where} |")
    path.write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    raise SystemExit(main())
