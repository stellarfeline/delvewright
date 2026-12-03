#!/usr/bin/env python3
"""What a gallery bot run performed, held to what the build exported (spec-0150 §9).

Both gallery bot jobs (`gallery bot`, `gallery party bot`) walk the gallery's
critical path with the one performer, and each run report states `inputs`,
`verbs` and `plays` (`harness/src/performance.ts`). This reads the report
beside the path the build exported and refuses a run that did not perform
what the path states.

## What it asserts

Always (criteria 6 and 7):

* the report's counts are the path's: `inputs.steps` is the number of inputs
  of the path's `perform` steps, `verbs.on_path` and `plays.on_path` the
  number of `perform` steps of a verb and of a play;
* every input was made and none failed (`inputs.failed` and
  `inputs.not_made` zero);
* every verb performed with no failure (`verbs.performed` equal to
  `verbs.on_path`, not zero, `verbs.failed` zero);
* every play performed with no failure (`plays.performed` equal to
  `plays.on_path`, not zero, `plays.failed` zero), each row performed and
  listing each of its inputs, in the path's order, with the word it ended in,
  and no key of `plays` or of a row saying a whole play was granted.

With `--build-log`, the build's own `perform binding:` line: every collapsed
form of the table is present in the build, and `verbs.by_verb` holds every
collapsed verb the forms name that the path walked holds.

## What the critical path must make

Both jobs walk the critical path alone, so what criteria 6 and 7 name is
asked of that path. Every case is a red when the path makes none of it: every
kind the run counts (`inputs.by_kind`, zeroes included), each on foot and,
where the kind can be made from a seat, aboard (`mount` and `dismount` are
each one case, `sneak` and `jump` are made on foot only: spec-0150 §2 and
§2.2), a
granted `go` and a granted act; and every collapsed verb the build's forms
name. One verb is a story world's by definition and is never asked of the
critical path: `expire` (a lapse is a world of its own). It is printed by
name with where it is performed — the world paths the release ladder's world
runs walk (`validation/branch-runs.sh`) — and sets no exit status.

With `--rides`, the gallery's rides: the path mounts a boat, a minecart and a
mount, and at least one ride stays aboard for an act from the seat (a step that
is no ride whose inputs are made `aboard`).

With `--party`, every play's row carries `members`, read on at least one
member present (spec-0150 §7); the readings are printed, never judged.

## Binding

Every count is printed with its denominator, each computed from the path the
build exported; a zero where the path holds objects is a red.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

ENDINGS = {"performed", "received", "sent", "granted"}
BINDING = re.compile(
    r"perform binding \(spec-0150 §9\): .*?; (\d+) of (\d+) collapsed form\(s\) present \(([^)]*)\);"
)


# spec-0150 §2 and §2.2: a `mount` boards from the ground and a `dismount`
# leaves a seat, each the one case of its kind (the export names the vehicle on
# both); a sneak and a jump in the saddle are refused by name, so each is owed
# on foot only. Every other kind is owed on foot and aboard.
BOARDING = {"mount", "dismount"}
ON_FOOT_ONLY = {"sneak", "jump"}
# A lapse is a story world's by definition: no critical path holds `expire`.
WORLD_VERBS = {"expire"}


def performs(path: dict) -> list[dict]:
    return [s for s in path["steps"] if s.get("action") == "perform"]


def check(path: dict, report: dict, log: str | None, rides: bool, party: bool) -> tuple[list[str], list[str]]:
    """The reds and the printed lines."""
    reds: list[str] = []
    out: list[str] = []
    steps = performs(path)
    verb_steps = [s for s in steps if "verb" in s["of"]]
    play_steps = [s for s in steps if "play" in s["of"]]
    n_inputs = sum(len(s["steps"]) for s in steps)

    inputs = report.get("inputs") or {}
    verbs = report.get("verbs") or {}
    plays = report.get("plays") or {}
    for name, rec in (("inputs", inputs), ("verbs", verbs), ("plays", plays)):
        if not rec:
            reds.append(f"the run report states no `{name}` record")
    if reds:
        return reds, out

    # The inputs.
    by_kind = inputs.get("by_kind", {})
    out.append(
        f"inputs: {inputs.get('steps')} stated by the report of {n_inputs} on the path's {len(steps)} perform step(s) — "
        + ", ".join(f"{k} {inputs.get(k)}" for k in ("performed", "received", "sent", "granted", "failed", "not_made"))
        + f"; by kind: {', '.join(f'{k} {v}' for k, v in by_kind.items())}"
    )
    if n_inputs == 0:
        reds.append("the path holds no input: the performance binds nothing")
    if inputs.get("steps") != n_inputs:
        reds.append(f"the report counts {inputs.get('steps')} input(s), the path states {n_inputs}")
    if inputs.get("failed") != 0 or inputs.get("not_made") != 0:
        reds.append(f"{inputs.get('failed')} input(s) failed and {inputs.get('not_made')} were not made")

    # The verbs.
    out.append(
        f"verbs: {verbs.get('performed')} performed, {verbs.get('failed')} failed of {verbs.get('on_path')} on the path "
        f"({len(verb_steps)} in the path); by verb: {json.dumps(verbs.get('by_verb'), sort_keys=True)}"
    )
    if verbs.get("on_path") != len(verb_steps):
        reds.append(f"the report counts {verbs.get('on_path')} verb step(s), the path states {len(verb_steps)}")
    if not verb_steps:
        reds.append("the path holds no verb written as inputs")
    if verbs.get("failed") != 0 or verbs.get("performed") != verbs.get("on_path"):
        reds.append(f"verbs: {verbs.get('performed')} performed and {verbs.get('failed')} failed of {verbs.get('on_path')}")

    # The plays.
    rows = plays.get("rows") or []
    out.append(
        f"plays: {plays.get('performed')} performed, {plays.get('failed')} failed of {plays.get('on_path')} on the path "
        f"({len(play_steps)} in the path), {len(rows)} row(s)"
    )
    if plays.get("on_path") != len(play_steps):
        reds.append(f"the report counts {plays.get('on_path')} play(s) on the path, the path states {len(play_steps)}")
    if not play_steps:
        reds.append("the path holds no play: the gallery's plays bind nothing")
    if plays.get("failed") != 0 or plays.get("performed") != plays.get("on_path"):
        reds.append(f"plays: {plays.get('performed')} performed and {plays.get('failed')} failed of {plays.get('on_path')}")
    granted_keys = [k for k in plays if "grant" in k] + [
        f"{r.get('play')}.{k}" for r in rows for k in r if "grant" in k
    ]
    if granted_keys:
        reds.append(f"the report says a whole play was granted: {', '.join(granted_keys)}")
    if len(rows) != len(play_steps):
        reds.append(f"{len(rows)} play row(s) for {len(play_steps)} play(s) on the path")
    for step, row in zip(play_steps, rows):
        want = [i["do"] for i in step["steps"]]
        got = [s.get("do") for s in row.get("steps", [])]
        if row.get("play") != step["of"]["play"]:
            reds.append(f"a play row names {row.get('play')} where the path performs {step['of']['play']}")
            continue
        if got != want:
            reds.append(f"{row['play']}: its row lists {got}, the path states {want}")
        loose = [f"steps/{j} {s.get('do')} {s.get('ends')}" for j, s in enumerate(row.get("steps", [])) if s.get("ends") not in ENDINGS]
        if row.get("verdict") != "performed" or loose:
            reds.append(f"{row['play']}: {row.get('verdict')}" + (f" ({'; '.join(loose)})" if loose else "") + (f" — {row['finding'].get('says')}" if row.get("finding") else ""))

    # The build's forms.
    if log is not None:
        lines = [m for m in BINDING.finditer(log)]
        if len(lines) != 1:
            reds.append(f"{len(lines)} `perform binding:` line(s) in the build's log; one is read")
        else:
            present, total, listed = int(lines[0].group(1)), int(lines[0].group(2)), lines[0].group(3)
            forms = {f.rsplit(" ", 1)[0]: int(f.rsplit(" ", 1)[1]) for f in listed.split(", ")}
            zero = sorted(f for f, n in forms.items() if n == 0)
            kinds = sorted({f.split(":", 1)[0] for f in forms})
            out.append(f"collapsed forms: {present} of {total} present in the build ({listed})")
            if total == 0 or len(forms) != total or present != total or zero:
                reds.append(f"collapsed forms: {present} of {total} present; absent: {', '.join(zero) or 'none'}")
            walked = sorted({str(st["of"]["verb"]) for st in verb_steps})
            missing = [k for k in kinds if k in walked and (verbs.get("by_verb") or {}).get(k, 0) < 1]
            elsewhere = [k for k in kinds if k not in walked]
            out.append(f"collapsed verbs performed on the path: {len([k for k in kinds if k in walked]) - len(missing)} of {len(kinds)}")
            worlds = [k for k in elsewhere if k in WORLD_VERBS]
            if worlds:
                out.append(
                    f"a story world's, not the critical path's: {', '.join(worlds)} — performed where a world run of "
                    "the release ladder walks it (`validation/branch-runs.sh`)"
                )
            unwalked = [k for k in elsewhere if k not in WORLD_VERBS]
            if unwalked:
                reds.append(f"collapsed verb(s) on no step of the path this job walks: {', '.join(unwalked)}")
            if missing:
                reds.append(f"collapsed verb(s) the run performed none of: {', '.join(missing)}")

    # The kinds made, on foot and aboard, and the granted `go` and act (criterion 7).
    cases: dict[str, int] = {}
    for st in steps:
        for i in st["steps"]:
            seat = "aboard" if "aboard" in i else "on foot"
            for key in (i["do"], f"{i['do']} {seat}"):
                cases[key] = cases.get(key, 0) + 1
            if i.get("granted"):
                key = "granted go" if i["do"] == "go" else "granted act"
                cases[key] = cases.get(key, 0) + 1
    owed = []
    for k in by_kind:
        if k in BOARDING:
            owed.append(k)
        else:
            owed += [f"{k} on foot"] + ([] if k in ON_FOOT_ONLY else [f"{k} aboard"])
    owed += ["granted go", "granted act"]
    absent = [c for c in owed if cases.get(c, 0) == 0]
    out.append(
        f"input cases on the path: {len(owed) - len(absent)} of {len(owed)} "
        f"({', '.join(f'{c} {cases.get(c, 0)}' for c in owed)})"
    )
    if not by_kind:
        reds.append("the report counts no kind: the input cases bind nothing")
    if absent:
        reds.append(f"input case(s) no step of the path this job walks makes: {', '.join(absent)}")

    # The rides.
    if rides:
        mounts = [i for s in steps for i in s["steps"] if i["do"] == "mount"]
        kinds = sorted({str(m.get("vehicle_kind")) for m in mounts})
        # An act from the seat: a step that is no ride whose inputs are made aboard.
        seated = [
            ("play" in s["of"] and s["of"]["play"]) or f"{s['of']['verb']} {s['of']['id']}"
            for s in steps
            if s["of"].get("verb") != "ride" and any("aboard" in i for i in s["steps"])
        ]
        ride_steps = sum(1 for s in verb_steps if s["of"]["verb"] == "ride")
        out.append(
            f"rides: {len(mounts)} mount(s) on {ride_steps} ride step(s) ({', '.join(kinds)}); "
            f"{len(seated)} act(s) made from a seat ({', '.join(seated)})"
        )
        if kinds != ["boat", "minecart", "mount"]:
            reds.append(f"the gallery's path mounts {kinds}, not one of each kind")
        if not seated:
            reds.append("no ride stays aboard: the gallery's act from a seat binds nothing")

    # The members.
    if party:
        read = [r for r in rows if r.get("members")]
        readings = sum(len(r["members"]) for r in read)
        out.append(f"members: {len(read)} of {len(rows)} play row(s) read on {readings} member reading(s)")
        for r in rows:
            for m in r.get("members") or []:
                said = [f"{h['term']} {h['reads']}" for h in m.get("holds", [])] + [
                    f"{y['item']} x{y['count']}" for y in m.get("yields", [])
                ]
                out.append(f"  {r['play']} on {m['name']}: {', '.join(said) or 'no term and no yield'}")
        unread = [r.get("play") for r in rows if not r.get("members")]
        if unread:
            reds.append(f"play(s) read on no member present: {', '.join(map(str, unread))}")
    return reds, out


def main() -> int:
    sys.stdout.reconfigure(newline="\n")
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--path", required=True, type=Path, help="the build's `critical-path.json`")
    ap.add_argument("--report", required=True, type=Path, help="the run's `run-report.json`")
    ap.add_argument("--build-log", type=Path, help="the build's stderr, which carries its `perform binding:` line")
    ap.add_argument("--rides", action="store_true", help="hold the path to one ride of each kind and one that stays")
    ap.add_argument("--party", action="store_true", help="hold every play's row to the members' readings")
    args = ap.parse_args()
    path = json.loads(args.path.read_text())
    report = json.loads(args.report.read_text())
    log = args.build_log.read_text() if args.build_log is not None else None
    reds, out = check(path, report, log, args.rides, args.party)
    for line in out:
        print(line)
    for r in reds:
        print(f"::error::{r}")
    return 1 if reds else 0


if __name__ == "__main__":
    sys.exit(main())
