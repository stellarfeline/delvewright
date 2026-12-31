#!/usr/bin/env python3
"""Only a job that has proven its commit may publish anything.

WHY THIS EXISTS

`release.yml` fills two kinds of shelf: crates.io, where a version is permanent,
and GitHub Releases, whose downloaders hold bytes that name a tag. Everything
that makes something public belongs in a job whose first command is the release
guard (`tools/ci/assert-proven-on-main.py`: the commit is on `main` and every
check is green for its tree). That is a claim about which job holds which verb,
and a comment in a workflow cannot hold a claim of that shape. This is the
executable form: a second, unguarded job that undrafts a release, or a
`gh release create` without `--draft` in one, is an ordinary red on the pull
request that writes it.

THE RULE. An act in a job the guard does not lead is a finding, whatever starts
the workflow. A registry act also needs the job to declare `environment:`: the
credential lives there and nowhere else. "Led by the guard" is
`tools/lib/release_guard.py`'s reading, shared with `check-release-guard.py`.

WHAT COUNTS AS A PUBLISHING ACT, and why each is one

  registry-token      `CARGO_REGISTRY_TOKEN`, in an env key or a `secrets.`
                      reference. Whoever can read it can publish, and the token
                      lives on the `crates-io` environment precisely so that
                      only a job declaring it can.
  cargo-publish       `cargo publish`, or `tools/ci/crates-io-publish.sh` invoked
                      with `--publish`. `--plan` is not an act: it reads the
                      registry and uploads nothing, so any job may run it.
  release-create      `gh release create` without `--draft` on the same command
                      (or a `gh api` POST to `/releases` without `draft=true`).
                      A release created without `--draft` is public the instant
                      it exists.
  release-undraft     `gh release edit … --draft=false`, or a `gh api` call
                      setting `draft=false` on a release. This is the act that
                      makes a draft public.
  release-tag         `.github/actions/write-release-tag`: a release tag names one
                      commit for good.

  draft-readback      not an act but its counterpart: an unguarded job that WRITES
                      to a release (`gh release upload|edit|delete`) must read
                      `isDraft` back in the same job. Uploading an asset to a
                      release that is already published is itself publishing, and
                      no static rule can tell which kind of release a tag names —
                      so the workflow refuses at run time and this refuses the
                      deletion of that refusal. What is checked is that the
                      readback is PRESENT, never that it is right; the shape it
                      has to have is in `release.yml`'s `shelf` job.

TWO POPULATIONS, because one of them is the way around the other

  A. every job in every `.github/workflows/*.yml`.
  B. every tracked shell script, plus every composite-action YAML under
     `.github/`. The release verbs (`release-create`, `release-undraft`) may not
     appear there AT ALL: a script is invoked by whichever job calls it, so a
     `gh release edit --draft=false` moved into `tools/something.sh` would be
     invisible to A while doing exactly what A forbids. The release is created
     and undrafted by the workflow alone, where the gate can see it.
     `cargo publish` is deliberately NOT an act in B — the registry upload
     legitimately lives inside `tools/ci/crates-io-publish.sh`, and it is that
     script's INVOCATION SITE, judged by A, that decides whether it can run.

Population A is read through `tools/lib/workflow_yaml.py`, the one shared parse
rule, which refuses constructs it does not implement rather than reading past
them into a clean pass — and reading the parsed structure rather than the file
text is also what keeps a workflow COMMENT that names a verb (this workflow's
header names `gh release edit <tag> --draft=false` while explaining it) from
being read as an act. Population B is raw text, because a shell script has no
structure a checker of this kind can use.

VACUITY: this exits non-zero when it finds no workflow, no job, no guarded job, or
no publishing act at all. A repository whose release workflow contains no
publishing act is one where the discovery rule broke — a renamed key, a glob
that matched nothing, a verb spelled some new way — and reporting that as a
clean tree would leave the one-way door unguarded and green.

Deterministic, offline, stdlib-only python3 (plus `git ls-files` for the tracked
file set, the same way `check-unsanctioned-identifiers.py` derives its own).

Usage:
  python3 tools/ci/check-release-publish-gate.py [--workflows DIR] [--repo DIR]

Exit 0 clean, 1 with one finding per offending job or file, 2 when the scan
itself did not bind.
"""

from __future__ import annotations

import argparse
import pathlib
import re
import subprocess
import sys
from typing import Any, Iterator

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "lib"))

from release_guard import COMMAND, guarded  # noqa: E402
from workflow_yaml import WorkflowYamlError, load  # noqa: E402

REPO = pathlib.Path(__file__).resolve().parents[2]

# --------------------------------------------------------------------------
# the acts
# --------------------------------------------------------------------------
# Each is matched against ONE logical line (backslash continuations joined), so
# `gh release create … --draft` is judged as the single command it is.

_GH_RELEASE = r"\bgh\s+(?:[^\n]*?\s)?release\s+"

RELEASE_CREATE = re.compile(_GH_RELEASE + r"create\b")
RELEASE_WRITE = re.compile(_GH_RELEASE + r"(?:create|edit|upload|delete)\b")
DRAFT_FLAG = re.compile(r"--draft(?:\s*=\s*|\s+)?(?:true)?(?:\s|$|\"|')")
DRAFT_FALSE = re.compile(r"--draft\s*(?:=|\s)\s*(?:false|0)\b")
RELEASE_EDIT = re.compile(_GH_RELEASE + r"edit\b")
GH_API = re.compile(r"\bgh\s+api\b")
API_RELEASES = re.compile(r"/releases\b|/releases/")
API_DRAFT_FALSE = re.compile(r"draft[\"']?\s*[:=]\s*[\"']?false\b")
API_DRAFT_TRUE = re.compile(r"draft[\"']?\s*[:=]\s*[\"']?true\b")
API_POST = re.compile(r"(?:-X|--method)\s+POST\b")

REGISTRY_TOKEN = re.compile(r"\bCARGO_REGISTRY_TOKEN\b")
CARGO_PUBLISH = re.compile(r"\bcargo\s+publish\b")
TAG_ACTION = re.compile(r"\.github/actions/write-release-tag\b")
PUBLISH_SCRIPT = re.compile(r"crates-io-publish\.sh\b[^\n]*?(?:^|\s)--publish\b")

# The API's own field name for the answer, and the only spelling that reads the
# state back. `--draft=false` mentions a draft and reads nothing, so it must not
# satisfy this — a job that writes to a release and only ever SETS the flag has
# not looked at what it is writing to.
DRAFT_READBACK = re.compile(r"\bisDraft\b")

REGISTRY_KINDS = frozenset({"registry-token", "cargo-publish"})


def acts_on_line(line: str, *, release_verbs_only: bool = False) -> list[tuple[str, str]]:
    """Every publishing act this one logical line performs, as (kind, why)."""
    found: list[tuple[str, str]] = []

    if RELEASE_CREATE.search(line) and not DRAFT_FLAG.search(line):
        found.append(
            ("release-create", "`gh release create` with no `--draft`: the release is public the instant it exists")
        )
    if RELEASE_EDIT.search(line) and DRAFT_FALSE.search(line):
        found.append(("release-undraft", "`gh release edit --draft=false`: this is what makes a draft public"))
    if GH_API.search(line) and API_RELEASES.search(line):
        if API_DRAFT_FALSE.search(line):
            found.append(("release-undraft", "a `gh api` call setting `draft=false` on a release"))
        elif API_POST.search(line) and not API_DRAFT_TRUE.search(line):
            found.append(("release-create", "a `gh api` POST creating a release without `draft=true`"))

    if release_verbs_only:
        return found

    if TAG_ACTION.search(line):
        found.append(("release-tag", "`write-release-tag`: a release tag names one commit for good"))
    if REGISTRY_TOKEN.search(line):
        found.append(("registry-token", "`CARGO_REGISTRY_TOKEN`: whoever can read it can publish to crates.io"))
    if CARGO_PUBLISH.search(line):
        found.append(("cargo-publish", "`cargo publish`: a one-way door — a version can never be reused or deleted"))
    if PUBLISH_SCRIPT.search(line):
        found.append(("cargo-publish", "`crates-io-publish.sh --publish`: the upload itself"))
    return found


def numbered_logical_lines(text: str) -> Iterator[tuple[int, str]]:
    """The text's lines with backslash continuations joined, each paired with the
    PHYSICAL line it starts on — so a finding names a line the file really has."""
    buffer = ""
    start = 1
    for number, raw in enumerate(text.replace("\r\n", "\n").split("\n"), start=1):
        if not buffer:
            start = number
        line = buffer + raw
        if line.rstrip().endswith("\\"):
            buffer = line.rstrip()[:-1] + " "
            continue
        buffer = ""
        yield start, line
    if buffer:
        yield start, buffer


def logical_lines(text: str) -> Iterator[str]:
    """The text's lines, with backslash continuations joined into one line."""
    for _, line in numbered_logical_lines(text):
        yield line


def scalars(node: Any) -> Iterator[str]:
    """Every string in a parsed subtree — mapping keys included.

    Keys matter: `CARGO_REGISTRY_TOKEN: ${{ secrets.… }}` puts the credential's
    name on the left of the colon.
    """
    if isinstance(node, str):
        yield node
    elif isinstance(node, dict):
        for key, value in node.items():
            if isinstance(key, str):
                yield key
            yield from scalars(value)
    elif isinstance(node, list):
        for value in node:
            yield from scalars(value)


# --------------------------------------------------------------------------
# population A — workflow jobs
# --------------------------------------------------------------------------
def check_workflows(directory: pathlib.Path) -> tuple[list[str], dict[str, int]]:
    findings: list[str] = []
    counts = {"files": 0, "jobs": 0, "guarded": 0, "acts": 0, "acts_guarded": 0, "readbacks": 0}

    files = sorted(p for p in directory.iterdir() if p.is_file() and p.suffix in (".yml", ".yaml"))
    counts["files"] = len(files)

    for path in files:
        rel = path.relative_to(REPO) if path.is_relative_to(REPO) else path
        try:
            doc = load(path.read_text(encoding="utf-8"))
        except WorkflowYamlError as exc:
            findings.append(
                f"{rel}: the shared workflow parser refused this file — {exc}\n"
                f"    Nothing here can say which of its jobs may publish, and an "
                f"unreadable gate is not a passed gate. Either simplify the construct "
                f"or teach tools/lib/workflow_yaml.py to read it."
            )
            continue

        jobs = (doc or {}).get("jobs")
        if not isinstance(jobs, dict):
            findings.append(
                f"{rel}: no `jobs:` mapping. A workflow file with no jobs is not "
                f"something this checker can bind to; if the file is not a workflow, "
                f"it does not belong in this directory."
            )
            continue

        for job_id, job in jobs.items():
            if not isinstance(job, dict):
                continue
            counts["jobs"] += 1
            proven = guarded(job)
            if proven:
                counts["guarded"] += 1

            text = "\n".join(scalars(job))
            job_acts: list[tuple[str, str]] = []
            writes_release = False
            for line in logical_lines(text):
                job_acts.extend(acts_on_line(line))
                if RELEASE_WRITE.search(line):
                    writes_release = True

            counts["acts"] += len(job_acts)
            if "environment" not in job:
                for kind, why in job_acts:
                    if kind in REGISTRY_KINDS:
                        findings.append(
                            f"{rel}: job {job_id!r} performs a registry act ({kind}) and declares no "
                            f"`environment:`.\n"
                            f"    {why}.\n"
                            f"    The credential lives on the `crates-io` environment alone; declare it."
                        )
            if proven:
                counts["acts_guarded"] += len(job_acts)
                continue

            for kind, why in job_acts:
                findings.append(
                    f"{rel}: job {job_id!r} performs a publishing act ({kind}) before proving its "
                    f"commit.\n"
                    f"    {why}.\n"
                    f"    Make `run: {COMMAND}` the job's first `run:` step, alone on its line and\n"
                    f"    with no `if`; or, for a release still being filled, create it with\n"
                    f"    `--draft` here (a DRAFT release publishes nothing) and undraft it in a\n"
                    f"    job that is guarded."
                )

            if writes_release:
                if DRAFT_READBACK.search(text):
                    counts["readbacks"] += 1
                else:
                    findings.append(
                        f"{rel}: job {job_id!r} writes to a GitHub Release, is not led by the "
                        f"release guard, and never reads the release's draft state back.\n"
                        f"    Uploading an asset to a release that is already published IS "
                        f"publishing, and no rule outside the run can tell which kind of release a\n"
                        f"    tag names. An unguarded job may touch a release only after reading\n"
                        f"    `isDraft` back from the API and refusing anything but a draft."
                    )

    return findings, counts


# --------------------------------------------------------------------------
# population B — scripts and composite actions
# --------------------------------------------------------------------------
SHEBANG = re.compile(rb"^#!.*\b(?:ba|da|k|z)?sh\b")


def tracked_files(repo: pathlib.Path) -> list[pathlib.Path]:
    out = subprocess.run(
        ["git", "-C", str(repo), "ls-files", "-z"],
        check=True,
        capture_output=True,
    ).stdout
    return [repo / name.decode("utf-8") for name in out.split(b"\0") if name]


def population_b(repo: pathlib.Path) -> list[pathlib.Path]:
    """Shell scripts and composite actions: everything a workflow job can call
    into that is not itself a workflow job."""
    chosen: list[pathlib.Path] = []
    for path in tracked_files(repo):
        if not path.is_file():
            continue
        relative = path.relative_to(repo).as_posix()
        if relative.startswith(".github/workflows/"):
            continue
        if path.suffix in (".sh", ".bash"):
            chosen.append(path)
            continue
        if relative.startswith(".github/") and path.suffix in (".yml", ".yaml"):
            chosen.append(path)
            continue
        try:
            with path.open("rb") as handle:
                first = handle.readline()
        except OSError:
            continue
        if SHEBANG.match(first):
            chosen.append(path)
    return sorted(set(chosen))


def check_scripts(repo: pathlib.Path) -> tuple[list[str], dict[str, int]]:
    findings: list[str] = []
    counts = {"files": 0, "acts": 0}
    for path in population_b(repo):
        counts["files"] += 1
        try:
            text = path.read_text(encoding="utf-8")
        except UnicodeDecodeError:
            continue
        rel = path.relative_to(repo).as_posix()
        for number, line in numbered_logical_lines(text):
            for kind, why in acts_on_line(line, release_verbs_only=True):
                counts["acts"] += 1
                findings.append(
                    f"{rel}:{number}: {kind} — {why}.\n"
                    f"    A script is invoked by whichever job calls it, so a release verb here is\n"
                    f"    invisible to the rule that every publishing act sits in a job that proved\n"
                    f"    its commit. Releases are created and undrafted by\n"
                    f"    `.github/workflows/release.yml` alone, where that rule can see it. Put the\n"
                    f"    verb in the guarded job, not behind a script."
                )
    return findings, counts


# --------------------------------------------------------------------------
def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="only a job that has proven its commit may publish")
    parser.add_argument("--workflows", type=pathlib.Path, default=REPO / ".github" / "workflows")
    parser.add_argument("--repo", type=pathlib.Path, default=REPO)
    args = parser.parse_args(argv)

    directory: pathlib.Path = args.workflows
    if not directory.is_dir():
        print(
            f"check-release-publish-gate: FAIL — {directory} is not a directory, so the scan "
            f"bound to nothing",
            file=sys.stderr,
        )
        return 2

    findings, counts = check_workflows(directory)
    script_findings, script_counts = check_scripts(args.repo)
    findings += script_findings

    binding = (
        f"{counts['files']} workflow(s), {counts['jobs']} job(s), {counts['guarded']} "
        f"led by the release guard; {counts['acts']} publishing act(s), {counts['acts_guarded']} of "
        f"them inside a guarded job; {counts['readbacks']} unguarded release-writer(s) proving the release "
        f"is a draft; {script_counts['files']} script(s)/composite action(s) scanned, "
        f"{script_counts['acts']} release verb(s) found there"
    )

    for zero, why in (
        (
            counts["files"] == 0,
            "a directory of workflows containing no workflow file is the enumeration breaking",
        ),
        (
            counts["jobs"] == 0,
            "no job was read out of any workflow, so nothing was judged",
        ),
        (
            counts["guarded"] == 0,
            "no job is led by the release guard — the proof this checker exists to bind "
            "publishing acts to does not run, and that is not a tree with nothing to guard",
        ),
        (
            counts["acts"] == 0,
            "no publishing act was found anywhere: this repository publishes to crates.io and "
            "to GitHub Releases, so finding none means the discovery rule broke (a renamed key, "
            "a verb spelled a new way) and reporting it as a pass would leave the one-way door "
            "unguarded and green",
        ),
        (
            script_counts["files"] == 0,
            "no script or composite action was scanned, so the way AROUND the workflow rule was "
            "never looked at",
        ),
    ):
        if zero:
            print(f"check-release-publish-gate: FAIL — {binding}. {why}.", file=sys.stderr)
            return 2

    if findings:
        print(f"check-release-publish-gate: {len(findings)} finding(s) — {binding}\n", file=sys.stderr)
        for finding in findings:
            print(f"  {finding}\n", file=sys.stderr)
        return 1

    print(
        f"check-release-publish-gate: OK — {binding}; every publishing act is inside a job "
        f"that proves its commit first"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
