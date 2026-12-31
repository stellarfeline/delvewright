#!/usr/bin/env python3
"""What a git TREE has already been proven to answer, looked up by its hash.

THE RULE

A workflow run states which tree it judged and which questions it asked there
(a RECORD); GitHub states how that run ended. A question is proven for a tree
when the newest finished run that asked it of exactly that tree, with exactly
this workflow definition, ended green. A caller that finds it proven does not
ask it again; in every other case it asks it in full.

THE RECORD

An artifact named `tree-proof-<tree hash>` holding one file, `tree-proof.json`:

    {"schema": 1, "tree": …, "workflow": ".github/workflows/x.yml",
     "workflow_blob": …, "asked": ["name", …], "carries": {"key": "value"}}

The record says what was ASKED and never how it ended: the verdict is the run's
own conclusion, read from the API, so a record written by a run that was later
cancelled or went red proves nothing. A question's NAME carries everything
outside the tree its answer depends on (another tree's hash, a release tag, an
image digest): a different input is a different name. `carries` holds facts about
what the run left behind (an artifact's sha256) for the caller that takes it.

WHAT IS NO EVIDENCE (the question is asked in full)

- no record, an expired one, or a record of another tree or workflow revision;
- a run still going, cancelled, or skipped;
- a run of another workflow, or of another repository (a fork's pull request).

WHAT WITHDRAWS A PROOF

- a newer finished run that asked the same question of the same tree and ended
  any other way than green.

WHAT CANNOT BE READ is an `Unreadable`: `ask` then answers "nothing is proven",
and a caller that must have a proof refuses.

Usage:
  tree_proof.py name                      the artifact's name for HEAD's tree
  tree_proof.py first-parent              HEAD's first parent, shallow or not
  tree_proof.py record --workflow P --asked-file F [--carry K=V …] --out FILE
  tree_proof.py ask --workflow P --out FILE
        writes {"<question>": {"run": id, "url": …, "carries": {…}}, …}, the
        questions proven for HEAD's tree; {} when nothing is, or when the
        answer cannot be read (said on stderr). Exit 0 either way.

`GITHUB_REPOSITORY` names the repository, `GITHUB_RUN_ID` the run asking (its
own record is never evidence), `GH_TOKEN` the credential (`actions: read`).
Stdlib only.
"""

from __future__ import annotations

import argparse
import io
import json
import os
import pathlib
import re
import subprocess
import sys
import urllib.error
import urllib.request
import zipfile
from dataclasses import dataclass
from typing import Any, Protocol

SCHEMA = 1
FILE = "tree-proof.json"
PREFIX = "tree-proof-"
REAL_API = "https://api.github.com"
TIMEOUT_SECONDS = 30
PER_PAGE = 100
MAX_RECORD_BYTES = 1 << 20
OID = re.compile(r"^[0-9a-f]{40}(?:[0-9a-f]{24})?$")
# A finished run with one of these conclusions judged nothing.
NO_VERDICT = frozenset({"cancelled", "skipped", "neutral", "stale", "action_required"})


class Unreadable(Exception):
    """An answer could not be read; nothing may be believed from it."""


class Api(Protocol):
    def json(self, path: str) -> Any: ...
    def bytes(self, path: str) -> bytes: ...


# ---------------------------------------------------------------- the API
class _NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *_args: Any, **_kwargs: Any) -> None:
        return None


class GitHub:
    """The REST API. `DW_GITHUB_API` overrides its base for a local fixture and
    is printed the moment it fires."""

    def __init__(self) -> None:
        self.base = (os.environ.get("DW_GITHUB_API") or REAL_API).rstrip("/")
        if self.base != REAL_API:
            print(f"tree-proof: DW_GITHUB_API={self.base} — NOT the real GitHub API", file=sys.stderr)
        self.token = os.environ.get("GH_TOKEN") or os.environ.get("GITHUB_TOKEN")

    def _request(self, path: str) -> urllib.request.Request:
        req = urllib.request.Request(
            f"{self.base}/{path}",
            headers={
                "Accept": "application/vnd.github+json",
                "X-GitHub-Api-Version": "2022-11-28",
                "User-Agent": "delvewright/tree_proof",
            },
        )
        if self.token:
            req.add_header("Authorization", f"Bearer {self.token}")
        return req

    def json(self, path: str) -> Any:
        try:
            with urllib.request.urlopen(self._request(path), timeout=TIMEOUT_SECONDS) as fh:  # noqa: S310
                return json.load(fh)
        except (OSError, ValueError) as exc:
            raise Unreadable(f"{path} -> {exc}") from exc

    def bytes(self, path: str) -> bytes:
        """An artifact's zip. The API answers a redirect to signed storage,
        which refuses a request that still carries the API credential, so the
        redirect is followed by hand without it."""
        try:
            try:
                with urllib.request.build_opener(_NoRedirect).open(self._request(path), timeout=TIMEOUT_SECONDS) as fh:
                    return fh.read(MAX_RECORD_BYTES + 1)
            except urllib.error.HTTPError as exc:
                target = exc.headers.get("Location") if exc.code in (301, 302, 303, 307, 308) else None
                if not target:
                    raise
            with urllib.request.urlopen(target, timeout=TIMEOUT_SECONDS) as fh:  # noqa: S310
                return fh.read(MAX_RECORD_BYTES + 1)
        except (OSError, ValueError) as exc:
            raise Unreadable(f"{path} -> {exc}") from exc


# ---------------------------------------------------------------- the tree
def git(repo: pathlib.Path, *args: str) -> str:
    r = subprocess.run(["git", "-C", str(repo), *args], capture_output=True, text=True)
    if r.returncode != 0:
        raise Unreadable(f"`git {' '.join(args)}` exited {r.returncode}: {r.stderr.strip()}")
    return r.stdout.strip()


def tree_of(repo: pathlib.Path, rev: str = "HEAD") -> str:
    return git(repo, "rev-parse", "--verify", f"{rev}^{{tree}}")


def blob_of(repo: pathlib.Path, path: str, rev: str = "HEAD") -> str:
    return git(repo, "rev-parse", "--verify", f"{rev}:{path}")


def first_parent(repo: pathlib.Path, rev: str = "HEAD") -> str:
    """The first parent the commit object names. `HEAD^1` cannot answer in a
    shallow clone, where git hides the parents of the boundary commit."""
    for line in git(repo, "cat-file", "commit", rev).splitlines():
        if line.startswith("parent "):
            return line.split()[1]
        if not line:
            break
    raise Unreadable(f"{rev} names no parent")


# ---------------------------------------------------------------- the record
def artifact_name(tree: str) -> str:
    return PREFIX + tree


def make_record(tree: str, workflow: str, blob: str, asked: list[str], carries: dict[str, str]) -> dict[str, Any]:
    return {
        "schema": SCHEMA,
        "tree": tree,
        "workflow": workflow,
        "workflow_blob": blob,
        "asked": sorted(set(asked)),
        "carries": carries,
    }


def read_record(payload: bytes) -> dict[str, Any]:
    if len(payload) > MAX_RECORD_BYTES:
        raise Unreadable("a record larger than any this tool writes")
    try:
        with zipfile.ZipFile(io.BytesIO(payload)) as zf:
            if zf.namelist() != [FILE] or zf.getinfo(FILE).file_size > MAX_RECORD_BYTES:
                raise Unreadable(f"a record artifact holds exactly one small `{FILE}`; this one holds {zf.namelist()[:5]}")
            rec = json.loads(zf.read(FILE).decode("utf-8"))
    except (zipfile.BadZipFile, ValueError, KeyError) as exc:
        raise Unreadable(f"a record that does not parse: {exc}") from exc
    ok = (
        isinstance(rec, dict)
        and rec.get("schema") == SCHEMA
        and all(isinstance(rec.get(k), str) for k in ("tree", "workflow", "workflow_blob"))
        and isinstance(rec.get("asked"), list)
        and all(isinstance(a, str) and a for a in rec["asked"])
        and isinstance(rec.get("carries"), dict)
        and all(isinstance(v, str) for v in rec["carries"].values())
    )
    if not ok:
        raise Unreadable("a record of another shape than this tool writes")
    return rec


# ---------------------------------------------------------------- the question
@dataclass(frozen=True)
class Proof:
    run: int
    url: str
    carries: dict[str, str]


def _artifacts(api: Api, repository: str, tree: str) -> list[dict[str, Any]]:
    name = artifact_name(tree)
    got: list[dict[str, Any]] = []
    page = 1
    while True:
        answer = api.json(f"repos/{repository}/actions/artifacts?name={name}&per_page={PER_PAGE}&page={page}")
        rows = answer.get("artifacts") if isinstance(answer, dict) else None
        total = answer.get("total_count") if isinstance(answer, dict) else None
        if not isinstance(rows, list) or not isinstance(total, int):
            raise Unreadable("the artifact listing did not answer a list")
        got += rows
        if len(got) >= total:
            return [a for a in got if isinstance(a, dict) and a.get("name") == name]
        if not rows:
            raise Unreadable(f"the artifact listing ended at {len(got)} of {total}")
        page += 1


def proven(
    api: Api, repository: str, workflow: str, tree: str, blob: str, own_run: int | None = None
) -> tuple[dict[str, Proof], list[str]]:
    """Every question proven for `tree`, and one line per record read."""
    said: list[str] = []
    verdicts: list[tuple[str, int, bool, dict[str, Any], str]] = []
    for art in _artifacts(api, repository, tree):
        run_id = (art.get("workflow_run") or {}).get("id")
        if not isinstance(run_id, int):
            raise Unreadable("an artifact names no run")
        if run_id == own_run:
            continue
        if art.get("expired"):
            said.append(f"run {run_id}: its record has expired")
            continue
        run = api.json(f"repos/{repository}/actions/runs/{run_id}")
        if not isinstance(run, dict):
            raise Unreadable(f"run {run_id} did not answer an object")
        if str(run.get("path") or "").split("@")[0] != workflow:
            said.append(f"run {run_id}: a run of {run.get('path')}, not of {workflow}")
            continue
        if (run.get("head_repository") or {}).get("full_name") != repository:
            said.append(f"run {run_id}: its head is not in {repository}")
            continue
        status, conclusion = run.get("status"), run.get("conclusion")
        if status != "completed" or conclusion in NO_VERDICT:
            said.append(f"run {run_id}: {status}/{conclusion}, no verdict")
            continue
        rec = read_record(api.bytes(f"repos/{repository}/actions/artifacts/{art['id']}/zip"))
        if rec["tree"] != tree:
            said.append(f"run {run_id}: its record is of tree {rec['tree']}")
            continue
        if rec["workflow"] != workflow or rec["workflow_blob"] != blob:
            said.append(f"run {run_id}: its record is of another revision of the workflow")
            continue
        started = run.get("run_started_at")
        if not isinstance(started, str) or not started:
            raise Unreadable(f"run {run_id} states no start")
        said.append(f"run {run_id}: {conclusion}, asked {len(rec['asked'])} question(s)")
        verdicts.append((started, run_id, conclusion == "success", rec, str(run.get("html_url") or "")))
    answer: dict[str, Proof] = {}
    for _, run_id, green, rec, url in sorted(verdicts, key=lambda v: (v[0], v[1])):
        for q in rec["asked"]:
            if green:
                answer[q] = Proof(run_id, url, rec["carries"])
            else:
                answer.pop(q, None)
    return answer, said


def own_run() -> int | None:
    raw = os.environ.get("GITHUB_RUN_ID", "")
    return int(raw) if raw.isdigit() else None


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description="what a git tree has already been proven to answer")
    ap.add_argument("--repo", type=pathlib.Path, default=pathlib.Path("."))
    sub = ap.add_subparsers(dest="cmd", required=True)
    sub.add_parser("name")
    sub.add_parser("first-parent")
    r = sub.add_parser("record")
    r.add_argument("--workflow", required=True)
    r.add_argument("--asked-file", type=pathlib.Path, required=True, help="one question per line")
    r.add_argument("--carry", action="append", default=[], metavar="K=V")
    r.add_argument("--out", type=pathlib.Path, required=True)
    a = sub.add_parser("ask")
    a.add_argument("--workflow", required=True)
    a.add_argument("--out", type=pathlib.Path, required=True)
    args = ap.parse_args(argv)
    sys.stdout.reconfigure(newline="\n")

    try:
        if args.cmd == "name":
            print(artifact_name(tree_of(args.repo)))
            return 0
        if args.cmd == "first-parent":
            print(first_parent(args.repo))
            return 0
        tree, blob = tree_of(args.repo), blob_of(args.repo, args.workflow)
        if args.cmd == "record":
            asked = [q for q in args.asked_file.read_text(encoding="utf-8").splitlines() if q]
            carries = dict(c.split("=", 1) for c in args.carry)
            rec = make_record(tree, args.workflow, blob, asked, carries)
            args.out.write_text(json.dumps(rec, indent=2, sort_keys=True) + "\n", encoding="utf-8", newline="\n")
            print(f"tree-proof: this run asks {len(rec['asked'])} question(s) of tree {tree}")
            return 0
    except (Unreadable, OSError, ValueError) as exc:
        print(f"tree-proof: FATAL — {exc}", file=sys.stderr)
        return 2

    answer: dict[str, Proof] = {}
    try:
        repository = os.environ.get("GITHUB_REPOSITORY") or ""
        if not repository:
            raise Unreadable("GITHUB_REPOSITORY is not set")
        answer, said = proven(GitHub(), repository, args.workflow, tree, blob, own_run())
        for line in said:
            print(f"tree-proof: {line}", file=sys.stderr)
        print(f"tree-proof: {len(answer)} question(s) already proven for tree {tree}", file=sys.stderr)
    except Unreadable as exc:
        print(f"::warning::tree-proof: the records of tree {tree} cannot be read ({exc}); everything runs", file=sys.stderr)
    out = {q: {"run": p.run, "url": p.url, "carries": p.carries} for q, p in sorted(answer.items())}
    args.out.write_text(json.dumps(out, indent=2) + "\n", encoding="utf-8", newline="\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
