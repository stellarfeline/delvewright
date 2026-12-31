"""Which workflow jobs run the release guard before anything else.

One reading of "this job is guarded", for the two gates that ask it:
`tools/ci/check-release-guard.py` (every job holding an environment is guarded)
and `tools/ci/check-release-publish-gate.py` (every publishing act sits in a
guarded job). The guard is `tools/ci/assert-proven-on-main.py`.

Stdlib only; reads the structure `tools/lib/workflow_yaml.py` parses.
"""

from __future__ import annotations

import re
from typing import Any

GUARD = "tools/ci/assert-proven-on-main.py"
COMMAND = f"python3 {GUARD}"

# The whole line: a trailing `|| true`, a pipe or a flag is not the guard.
GUARD_CALL = re.compile(r"^python3\s+(?:\./)?" + re.escape(GUARD) + r"\s*$")
# Lines allowed to precede the invocation inside the guard step's own script.
PRELUDE = re.compile(r"^set\s+-[a-z]*e[a-z]*(?:\s+pipefail)?$")


def first_run_step(steps: list[Any]) -> tuple[int, dict[str, Any]] | None:
    for index, step in enumerate(steps):
        if isinstance(step, dict) and step.get("run") is not None:
            return index, step
    return None


def leads(script: str) -> bool:
    """Whether the guard is the first command of a `run:` script."""
    for raw in script.splitlines():
        line = raw.strip()
        if line == "" or line.startswith("#") or PRELUDE.match(line):
            continue
        return bool(GUARD_CALL.match(line))
    return False


def guarded(job: dict[str, Any]) -> bool:
    """The job's first command is the guard, and nothing lets it pass over a
    refusal: the step has no `if` and no `continue-on-error`."""
    steps = job.get("steps")
    found = first_run_step(steps) if isinstance(steps, list) else None
    if found is None:
        return False
    step = found[1]
    return leads(str(step["run"])) and "if" not in step and "continue-on-error" not in step
