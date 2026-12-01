#!/usr/bin/env python3
"""Every judged verdict in a study record declares what bounded it.

A study's rubric answers are judgements, and a judgement is only as good as the
instrument that took the picture. Study 0001 answered R1 `partial` for run 1 and
said, in the same section, that the renderer had no camera an author could aim
and that this "alone is the whole of R1's `partial`". The disclaimer was three
paragraphs away from the verdict; the verdict is what later rounds cite. When an
aimable camera arrived and the same delivered bytes were re-photographed
square-on, the answer was `yes` — the study had understated its own result for
as long as the record existed, and nothing in the toolchain could say so.

So: a verdict is `artifact-bound` (the instrument could frame the thing being
judged, and the answer is about the artifact) or `instrument-bound` (it could
not, and the answer is partly about the tooling — in which case the blocker is
named, so it can be fixed and the verdict re-taken). The declaration lives beside
the verdict, in the same file, and this gate is what makes it exist.

Why a check and not a line in the methodology doc: a doc line is not an
invocation (CLAUDE.md). The event guarded here is "a study record states a
judged verdict", and its entry points are enumerable — every `study-*.md` under
docs/studies/, every `## Run N — result` section in it, every rubric row that
carries a bolded verdict. A record cannot gain a run, or a rubric answer,
without gaining the declaration.

Deterministic, offline, stdlib-only python3. States its binding counts; a study
record that yields zero verdicts is a finding, not a pass, because the most
likely cause is that the rubric table was reformatted out from under this
parser.
"""

import pathlib
import re
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))

from lib import mdtable  # noqa: E402

ROOT = pathlib.Path(__file__).resolve().parents[2]
STUDIES = ROOT / "docs" / "studies"

RUN_HEADING = re.compile(r"^##\s+Run\s+(\d+)\s+—\s+result\s*$")
BOUNDS_HEADING = re.compile(r"^##\s+Instrument bounds\b")
VERDICT = re.compile(r"\*\*(yes|partial|no)\*\*", re.IGNORECASE)
RUBRIC_CELL = re.compile(r"^(R\d+)\b")
BOUNDS_CELL = re.compile(r"^(R\d+)\s+run\s+(\d+)$")
INSTRUMENT_BOUND = re.compile(r"^instrument-bound\s+—\s+\S.*$")


ROW_SHAPED = re.compile(r"^\s{0,3}\|")


def table_rows(text):
    """`(line number -> cells, detached rows)` for one study record.

    A verdict and the declaration that bounds it are both read off tables, and a
    blank line ends a pipe table — so a row under one renders as a paragraph of
    literal pipe characters. That is the whole failure this gate exists to
    prevent, arriving through its own parser: a bounds row a reader cannot see
    used to satisfy the declaration for a verdict three paragraphs away. The
    tables are therefore read by `tools/lib/mdtable.py`, and a row no table
    holds is a problem rather than an answer.
    """
    rows, detached = mdtable.rows_matching(text, ROW_SHAPED)
    return {r.lineno: list(r.cells) for r in rows}, detached


def audit(path):
    """(problems, verdict_pairs, bounds_rows) for one study record."""
    problems = []
    text = path.read_text(encoding="utf-8")
    lines = text.splitlines()
    by_line, detached = table_rows(text)
    for lineno, line in detached:
        problems.append(
            f"{path.name}:{lineno} is a table row that no table contains — a "
            f"blank line above it ended the table, so the record shows it as a "
            f"paragraph of literal pipe characters and it declares nothing to a "
            f"later reader: {line[:90]}"
        )

    runs = [m.group(1) for line in lines if (m := RUN_HEADING.match(line))]
    # A judged verdict is (rubric id, THE RUN WHOSE SECTION IT IS IN) — not the
    # cross product of every rubric id with every run. A record whose run 1 is
    # written down and not yet performed has a `## Run 1 — result` heading and no
    # answers under it, and demanding a declaration there asks the author to
    # certify an instrument for a judgement nobody made. The cross product is the
    # same defect this gate exists to catch: a set that is easy to compute
    # standing in for the set the sentence names.
    judged, bounds = set(), {}
    in_bounds = False
    current_run = None

    for n, line in enumerate(lines, start=1):
        if line.startswith("## "):
            in_bounds = bool(BOUNDS_HEADING.match(line))
            m = RUN_HEADING.match(line)
            current_run = m.group(1) if m else None
        row = by_line.get(n)
        if row is None or not row:
            continue
        head = RUBRIC_CELL.match(row[0])
        if not head:
            continue
        if in_bounds:
            b = BOUNDS_CELL.match(row[0])
            if not b:
                problems.append(
                    f"{path.name}: instrument-bounds row `{row[0]}` is not of the "
                    f"form `R<n> run <k>`"
                )
                continue
            if len(row) < 3 or not row[2]:
                problems.append(
                    f"{path.name}: {row[0]} declares no instrument in its "
                    f"`Judged from` cell"
                )
            bound = row[1] if len(row) > 1 else ""
            if bound != "artifact-bound" and not INSTRUMENT_BOUND.match(bound):
                problems.append(
                    f"{path.name}: {row[0]} is bound `{bound}` — must be exactly "
                    f"`artifact-bound`, or `instrument-bound — <named blocker>`"
                )
            bounds[(b.group(1), b.group(2))] = bound
        elif current_run is not None and any(VERDICT.search(c) for c in row[1:]):
            judged.add((head.group(1), current_run))

    if not runs:
        problems.append(f"{path.name}: no `## Run <n> — result` section")
    if not judged:
        problems.append(
            f"{path.name}: zero rubric verdicts found — a study record with no "
            f"judged verdict is a finding, not a pass"
        )

    required = judged
    for key in sorted(required - set(bounds)):
        problems.append(
            f"{path.name}: {key[0]} run {key[1]} is judged but declares no "
            f"instrument bound — add a row to `## Instrument bounds`"
        )
    for key in sorted(set(bounds) - required):
        problems.append(
            f"{path.name}: `{key[0]} run {key[1]}` declares an instrument bound "
            f"but no such verdict is judged in this record"
        )
    return problems, required, bounds


def main():
    if not STUDIES.is_dir():
        # The gate is bound to a path, and a path that moved leaves it bound to
        # nothing: absence is a refusal, never a pass.
        print(
            "check-study-verdicts: docs/studies/ absent — the gate binds to "
            "nothing; restore the directory or point the gate at where the "
            "study records now live"
        )
        return 1

    files = sorted(STUDIES.glob("study-*.md"))
    problems, verdicts, artifact, instrument = [], 0, 0, 0
    for path in files:
        p, required, bounds = audit(path)
        problems += p
        verdicts += len(required)
        # Split by kind. A single `declared` total labelled with ONE of the two
        # kinds is the defect this whole gate exists to catch, one layer out:
        # the count would be right and the sentence would not be about it.
        artifact += sum(1 for b in bounds.values() if b == "artifact-bound")
        instrument += sum(1 for b in bounds.values() if INSTRUMENT_BOUND.match(b))

    print(
        f"check-study-verdicts: {len(files)} study record(s), {verdicts} judged "
        f"verdict(s), {artifact} artifact-bound + {instrument} instrument-bound "
        f"declaration(s)"
    )
    if files and not verdicts:
        problems.append(
            "no judged verdict was found in any study record — this gate is "
            "bound to nothing"
        )
    for line in problems:
        print(f"  FAIL {line}")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
