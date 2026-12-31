#!/usr/bin/env python3
"""Every job that holds an environment proves its commit first, or the tree is red.

WHY THIS EXISTS

`CARGO_REGISTRY_TOKEN` lives on the `crates-io` GitHub Environment, and a
crates.io version can never be deleted or reused. What stands in front of that
door is `tools/ci/assert-proven-on-main.py`: the commit is on `main`, its push
run is green, and every check has a green answer for its tree. A guard invoked
by hand in each job is a convention the next job does not inherit, so this binds
it to the object class: a job that declares `environment:`.

WHAT IT ASSERTS, per such job

1. the environment's name can be read, and the job has steps that run a command;
2. its FIRST `run:` step is the guard, alone (`uses: actions/checkout` may
   precede it: it touches nothing outside the runner);
3. nothing lets the job pass over a refusal: the step has no `if` and no
   `continue-on-error`, and the guard is the whole command line.

Reads workflows through `tools/lib/workflow_yaml.py`, the one shared parse rule;
"guarded" is `tools/lib/release_guard.py`'s, shared with
`check-release-publish-gate.py`. A file it cannot parse is a finding. States its
binding count and refuses a zero. Deterministic, offline, stdlib-only python3.

Usage:
  python3 tools/ci/check-release-guard.py [--workflows DIR]

Exit 0 clean, 1 with one finding per job, 2 when the scan itself did not bind.
"""

from __future__ import annotations

import argparse
import pathlib
import sys
from typing import Any

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "lib"))

from release_guard import COMMAND, GUARD, first_run_step, guarded, leads  # noqa: E402
from workflow_yaml import WorkflowYamlError, load  # noqa: E402

REPO = pathlib.Path(__file__).resolve().parents[2]


def workflows(directory: pathlib.Path) -> list[pathlib.Path]:
    """The population: every workflow file in the directory. Nothing is excluded."""
    return sorted(p for p in directory.iterdir() if p.is_file() and p.suffix in (".yml", ".yaml"))


def environment_name(value: Any) -> str | None:
    """The environment a job declares, as a string, or None if it cannot be read."""
    if isinstance(value, dict):
        value = value.get("name")
    return value if isinstance(value, str) else None


def step_label(step: dict[str, Any], index: int) -> str:
    name = step.get("name")
    return f"{name!r}" if isinstance(name, str) else f"step #{index + 1}"


def judge_job(job: dict[str, Any]) -> str | None:
    env = environment_name(job.get("environment"))
    if env is None:
        return (
            f"declares `environment:` in a shape this checker cannot read a name out of "
            f"({job.get('environment')!r}).\n"
            f"    Write it as `environment: <name>` or as a mapping with a `name:` key."
        )
    steps = job.get("steps")
    if not isinstance(steps, list) or not steps:
        return (
            f"holds environment {env!r} and has no steps this checker can read.\n"
            f"    A job that can reach an environment's secrets runs `{COMMAND}` first; a job "
            f"with no steps of its own (a reusable-workflow call) cannot, so it must not hold one."
        )
    found = first_run_step(steps)
    if found is None:
        return (
            f"holds environment {env!r} and runs no command at all, so it never proves its commit.\n"
            f"    Add `run: {COMMAND}` as its first `run:` step."
        )
    index, step = found
    if guarded(job):
        return None
    if leads(str(step["run"])):
        return (
            f"holds environment {env!r} and may pass over a refusal: its guard step "
            f"({step_label(step, index)}) carries an `if` or a `continue-on-error`.\n"
            f"    The guard runs always and its refusal ends the job; remove the key."
        )
    return (
        f"holds environment {env!r}, but its first `run:` step ({step_label(step, index)}) is not "
        f"{GUARD}.\n"
        f"    Move `run: {COMMAND}`, alone on its line, ahead of every other `run:` step in this "
        f"job (a `uses: actions/checkout` before it is fine)."
    )


def check(directory: pathlib.Path) -> tuple[list[str], int, int]:
    findings: list[str] = []
    files = workflows(directory)
    held = 0
    for path in files:
        rel = path.relative_to(REPO) if path.is_relative_to(REPO) else path
        try:
            doc = load(path.read_text(encoding="utf-8"))
        except WorkflowYamlError as exc:
            findings.append(
                f"{rel}: the shared workflow parser refused this file — {exc}\n"
                f"    An unreadable workflow is not a guarded one. Simplify the construct or "
                f"teach tools/lib/workflow_yaml.py to read it."
            )
            continue
        jobs = (doc or {}).get("jobs")
        if not isinstance(jobs, dict):
            findings.append(f"{rel}: no `jobs:` mapping, so there is nothing here to bind to.")
            continue
        for job_id, job in jobs.items():
            if not isinstance(job, dict) or "environment" not in job:
                continue
            held += 1
            finding = judge_job(job)
            if finding:
                findings.append(f"{rel}: job {job_id!r} {finding}")
    return findings, len(files), held


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--workflows", type=pathlib.Path, default=REPO / ".github" / "workflows")
    directory: pathlib.Path = parser.parse_args(argv).workflows

    def unbound(why: str) -> int:
        print(f"check-release-guard: FAIL — {why}", file=sys.stderr)
        return 2

    if not directory.is_dir():
        return unbound(f"{directory} is not a directory, so the scan bound to nothing")
    if not (REPO / GUARD).is_file():
        return unbound(f"{GUARD} does not exist, and it is the remedy every finding would prescribe")

    findings, scanned, held = check(directory)
    binding = f"{scanned} workflow(s) scanned, {held} job(s) holding an environment"
    if scanned == 0:
        return unbound(f"{binding}: the enumeration broke")
    if findings:
        print(f"check-release-guard: {len(findings)} finding(s) — {binding}\n", file=sys.stderr)
        for finding in findings:
            print(f"  {finding}", file=sys.stderr)
        return 1
    if held == 0:
        return unbound(f"{binding}: this repository publishes to crates.io, so the discovery rule broke")
    print(f"check-release-guard: OK — {binding}; each runs {GUARD} first")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
