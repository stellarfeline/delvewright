#!/usr/bin/env python3
"""The gallery's plays are tried, and each trial probe is red where it says (spec-0149 §14).

## What it judges

A play states what a campaign's own content does; a trial runs the play on the
pinned game by one test body and keeps its verdict (`delvec trial`). This gate
is the engine's own proof that the trial machinery judges real content right,
in both directions, on every pull request:

1. **The primary's plays are tried, cold.** The gallery is materialised into a
   scratch campaign (`gallery_domain.materialise`), built, and every trial run
   with `delvec trial --all`. Exit 0, every premise `tried`, and the ledger
   holds a green row at the plan's key for every play.
2. **Every kind a trial performs is performed.** From the plan's step rows
   (`do`, `mounted`, `how`): every step kind the schema export declares is
   performed on foot, and in the saddle where the kind allows it, and a granted
   `go` and a granted act are among the steps. A kind a trial cannot make
   (`DW1164`) or the play's own rules forbid in one of the two states is named
   in `NOT_PERFORMABLE` with its reason, and is not owed there.
3. **Each trial probe is red with its code, its arm and its step.** A trial
   probe is a probe under `gallery/probes/` whose code is one the primary's
   trial plan can end in (`gallery_domain.trial_codes`) — the object, not the
   probe, says which. Each is materialised, built, tried cold, and must exit 2
   with exactly one red premise whose ledger row names the probe's code, the
   arm its `trial.arm` names and the step its `trial.step` names.

The coverage gate (`check-gallery-coverage.py`) runs every probe through
`validate` and `build`; it hands a probe the build accepts and whose code its
own trial plan names to this gate, by the same function.

## Binding

Prints the run's own `trial binding:` and `premises:` lines, then
`gallery trials: P of P play(s) tried green; kinds: f of F on foot, m of M
mounted, granted go g, granted act a; trial probes: r of R red with their code
at their step`. A count of zero plays, zero kinds or zero trial probes is red:
a gate that tried nothing is not a pass.

## Where the ledgers live

Every trial runs in a scratch campaign under `--work`, so its ledger and server
logs (`<campaign>/.out/`) never land in the checkout: a gallery verdict is one
machine's measurement of one build, and is never committed (spec-0149 §8).

Usage:
  EULA=TRUE python3 tools/ci/check-gallery-trials.py --delvec target/debug/delvec \\
      --prefabs gallery-prefabs [--work DIR]

Exit 0 green, 1 red.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "lib"))
import gallery_domain  # noqa: E402
from delvec_bin import resolve as resolve_delvec  # noqa: E402

REPO = Path(__file__).resolve().parents[2]

# What a trial cannot perform, or a play may not hold, in one of the two
# states (spec-0149 §4, spec-0147 §2): (kind, mounted) -> the reason. Every
# other (kind, state) the schema export declares is owed a performed step.
NOT_PERFORMABLE = {
    ("mount", True): "a `mount` while the body rides is refused (`DW1160`)",
    ("dismount", False): "a `dismount` with nothing mounted is refused (`DW1160`)",
    ("jump", True): "a `jump` in the saddle is the vehicle's, which no trial makes (`DW1164`)",
    ("sneak", True): "the flag a sneak sets unseats the rider a tick later (spec-0149 U4): "
    "a crouch in the saddle is a `dismount`",
}


def die(msg: str) -> "None":
    print(f"gallery trials: FAIL — {msg}", file=sys.stderr)
    raise SystemExit(1)


def step_kinds(delvec: Path) -> list[str]:
    """Every step kind the schema export declares (`{"do": {"const": …}}`)."""
    r = subprocess.run([str(delvec), "schema", "--stage", "all"], capture_output=True, text=True)
    if r.returncode != 0:
        die(f"`delvec schema --stage all` exited {r.returncode}: {r.stderr.strip()}")
    found: set[str] = set()

    def walk(o):
        if isinstance(o, dict):
            do = o.get("properties", {}).get("do") if isinstance(o.get("properties"), dict) else None
            if isinstance(do, dict) and isinstance(do.get("const"), str):
                found.add(do["const"])
            for v in o.values():
                walk(v)
        elif isinstance(o, list):
            for v in o:
                walk(v)

    walk(json.loads(r.stdout))
    if not found:
        die("the schema export declares ZERO step kinds: the kinds this gate owes bind to nothing")
    return sorted(found)


def build(delvec: Path, campaign: Path, out: Path, prefabs: Path, label: str) -> None:
    r = subprocess.run(
        [str(delvec), "build", str(campaign), "-o", str(out), "--prefabs", str(prefabs)],
        capture_output=True,
        text=True,
    )
    if r.returncode != 0:
        errors = [ln for ln in r.stderr.splitlines() if re.match(r"(DW\d+ \[error\]|error|internal error)", ln)]
        sys.stderr.write("\n".join(errors[:20] or r.stderr.splitlines()[-20:]) + "\n")
        die(f"{label}: `delvec build` exited {r.returncode}")
    for line in r.stderr.splitlines():
        if line.startswith("trial packs:"):
            print(f"{label}: {line}")


def trial(delvec: Path, campaign: Path, out: Path, label: str) -> tuple[int, list[str], list[dict]]:
    """`delvec trial --all --json` over one build: its status, its stderr lines,
    its one-object-a-premise stdout."""
    t0 = time.monotonic()
    r = subprocess.run(
        [str(delvec), "trial", str(campaign), "--build", str(out), "--all", "--json",
         "--engine", str(REPO)],
        capture_output=True,
        text=True,
    )
    lines = r.stderr.splitlines()
    for line in lines:
        if line.startswith(("trial ", "premises:")) and "budget" not in line:
            print(f"{label}: {line}")
    print(f"{label}: `delvec trial --all` exited {r.returncode} in {time.monotonic() - t0:.0f} s")
    rows = [json.loads(x) for x in r.stdout.splitlines() if x.strip().startswith("{")]
    return r.returncode, lines, rows


def ledger_rows(campaign: Path) -> dict[str, dict]:
    p = campaign / ".out" / "trial-ledger.json"
    if not p.is_file():
        return {}
    return {row["play"]: row for row in json.loads(p.read_text()).get("rows", [])}


def plan(out: Path) -> dict:
    p = out / "validation" / "trial-plan.json"
    if not p.is_file():
        die(f"the build `{out}` wrote no `validation/trial-plan.json`")
    return json.loads(p.read_text())


def judge_primary(delvec: Path, prefabs: Path, work: Path, kinds: list[str]) -> tuple[tuple, set]:
    camp, out = work / "primary" / "campaign", work / "primary" / "build"
    gallery_domain.materialise(camp)
    build(delvec, camp, out, prefabs, "primary")
    doc = plan(out)
    trials = doc.get("trials", [])
    if not trials:
        die("the primary's trial plan holds ZERO trials: the gallery's plays bind to nothing")
    status, _, rows = trial(delvec, camp, out, "primary")
    if status != 0:
        die(f"`delvec trial --all` over the primary exited {status}, not 0: a play is red or "
            "was not judged (the rows above say which)")
    led = ledger_rows(camp)
    for t in trials:
        row = led.get(t["play"])
        if row is None or row.get("key") != t["key"] or row.get("verdict") != "green":
            die(f"{t['play']}: the ledger holds no green row at the plan's key")
    if sorted(r.get("play") for r in rows) != sorted(t["play"] for t in trials) or any(
        r.get("state") != "tried" for r in rows
    ):
        die(f"`delvec trial --json` does not say every premise tried: {rows}")

    # ---- every kind performed, on foot and mounted ----
    seen: set[tuple[str, bool]] = set()
    granted_go = granted_act = 0
    for t in trials:
        for s in t["steps"]:
            if s["how"] == "performed":
                seen.add((s["do"], bool(s["mounted"])))
            elif s["how"] == "granted":
                granted_go += 1
            elif s["how"] == "applied":
                granted_act += 1
    owed = {(k, m) for k in kinds for m in (False, True)} - set(NOT_PERFORMABLE)
    missing = sorted(owed - seen)
    if missing:
        die("no gallery play performs "
            + ", ".join(f"`{k}` {'mounted' if m else 'on foot'}" for k, m in missing))
    if not granted_go or not granted_act:
        die(f"the gallery's plays hold {granted_go} granted go(s) and {granted_act} granted "
            "act(s): a trial owes one of each")
    foot = sorted(k for k, m in owed if not m)
    mounted = sorted(k for k, m in owed if m)
    print(f"kinds performed on foot: {len(foot)} of {len(foot)} ({', '.join(foot)}); in the "
          f"saddle: {len(mounted)} of {len(mounted)} ({', '.join(mounted)}); not owed: "
          + "; ".join(f"`{k}` {'mounted' if m else 'on foot'} — {why}"
                      for (k, m), why in sorted(NOT_PERFORMABLE.items())))
    summary = (len(trials), len(foot), len(mounted), granted_go, granted_act)
    return summary, gallery_domain.trial_codes(out)


def judge_probe(delvec: Path, prefabs: Path, work: Path, pd: Path, manifest: dict) -> str:
    name, code, want = pd.name, manifest["code"], manifest.get("trial")
    if not isinstance(want, dict) or "arm" not in want or "step" not in want:
        die(f"probe `{name}` names `{code}`, a verdict of `delvec trial`, and declares no "
            "`trial: {arm, step}` to be held to")
    camp, out = work / "probes" / name / "campaign", work / "probes" / name / "build"
    try:
        gallery_domain.materialise(camp, pd)
    except gallery_domain.PatchError as e:
        die(f"probe `{name}` {e}")
    build(delvec, camp, out, prefabs, name)
    status, lines, rows = trial(delvec, camp, out, name)
    if status != 2:
        die(f"probe `{name}`: `delvec trial` exited {status}, not 2 (a premise red)")
    red = [r for r in rows if r.get("state") == "red"]
    if len(red) != 1:
        die(f"probe `{name}`: {len(red)} red premise(s), not exactly one: {rows}")
    row = ledger_rows(camp).get(red[0]["play"]) or {}
    got = (row.get("code"), row.get("arm"), row.get("step"))
    if got != (code, want["arm"], want["step"]):
        die(f"probe `{name}`: red with code {got[0]}, arm {got[1]!r}, step {got[2]}; it "
            f"declares {code}, arm {want['arm']!r}, step {want['step']}")
    cell = next((m.group(1) for ln in lines if (m := re.search(r"\(cell (-?\d+ -?\d+ -?\d+)\)", ln))), None)
    return (f"{name}: {code} at step {want['step']}, {want['arm']}"
            + (f", cell {cell}" if cell else ""))


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--delvec", help="the `delvec` to run (`tools/lib/delvec_bin.py` resolves it)")
    ap.add_argument("--prefabs", required=True, help="the gallery's prefab directory")
    ap.add_argument("--work", help="the scratch directory the campaigns, builds and ledgers go in "
                    "(default: a new temporary directory, removed after)")
    args = ap.parse_args()
    if os.environ.get("EULA", "").upper() != "TRUE":
        die("EULA=TRUE is not in the environment: a trial starts the pinned server, and "
            "accepting the Minecraft EULA is the operator's act, never this tool's")
    delvec = resolve_delvec(args.delvec, repo=REPO, caller="check-gallery-trials")
    prefabs = Path(args.prefabs).resolve()
    work = Path(args.work).resolve() if args.work else Path(tempfile.mkdtemp(prefix="gallery-trials-"))
    if args.work:
        shutil.rmtree(work, ignore_errors=True)
    work.mkdir(parents=True)
    t0 = time.monotonic()
    try:
        kinds = step_kinds(delvec)
        (plays, foot, mounted, ggo, gact), codes = judge_primary(delvec, prefabs, work, kinds)
        probe_dirs = sorted(p for p in (gallery_domain.GALLERY / "probes").iterdir() if p.is_dir())
        trial_probes = []
        for pd in probe_dirs:
            m = json.loads((pd / "probe.json").read_text())
            if m.get("code") in codes:
                trial_probes.append((pd, m))
            elif "trial" in m:
                die(f"probe `{pd.name}` declares `trial`, and `{m.get('code')}` is no code the "
                    "gallery's trial plan can end in")
        if not trial_probes:
            die(f"ZERO of the {len(probe_dirs)} probe(s) name a trial verdict: the refusals "
                "of `delvec trial` are proven by nothing")
        said = [judge_probe(delvec, prefabs, work, pd, m) for pd, m in trial_probes]
        for s in said:
            print(f"trial probe {s}")
    finally:
        if not args.work:
            shutil.rmtree(work, ignore_errors=True)
    print(
        f"gallery trials: {plays} of {plays} play(s) tried green; kinds: {foot} of {foot} on "
        f"foot, {mounted} of {mounted} mounted, granted go {ggo}, granted act {gact}; trial "
        f"probes: {len(trial_probes)} of {len(trial_probes)} red with their code at their step "
        f"(of {len(probe_dirs)} probe(s) listed); {time.monotonic() - t0:.0f} s"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
