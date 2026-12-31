#!/usr/bin/env python3
"""Refuse to publish a commit that is not on `main` with every check green.

The first `run:` step of every job that publishes anything
(`tools/ci/check-release-guard.py` binds it there). It judges HEAD of the
checkout it runs in — the commit whose bytes the job is about to publish.

WHAT IT REFUSES

1. HEAD is not an ancestor of `origin/main`.
2. The CI run of HEAD's own push to `main` is missing, not finished, or ended
   any other way than green.
3. A question of `.github/ci-reach.toml` has no green run that asked it of
   HEAD's TREE with HEAD's workflow (`tools/lib/tree_proof.py`). A push run may
   be green because an earlier run of the same tree already answered; this reads
   the answers themselves, so a job nobody ever ran on this tree is a refusal
   and not a skip that looks green.

An answer that cannot be read is a refusal. States how many questions it found
proven, out of how many the table asks; a table that asks none is a refusal.

Env: GITHUB_REPOSITORY, GH_TOKEN (the job needs `actions: read`), and a checkout
with full history. Exit 0 proven, 1 refused.

Usage: python3 tools/ci/assert-proven-on-main.py
"""

from __future__ import annotations

import os
import pathlib
import subprocess
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "lib"))

import ci_reach  # noqa: E402
import tree_proof  # noqa: E402

REPO = pathlib.Path(__file__).resolve().parents[2]
WORKFLOW = ".github/workflows/ci.yml"


def push_run_refusal(api: tree_proof.Api, repository: str, commit: str) -> str | None:
    """Why the CI run of this commit's push to `main` does not carry it."""
    name = WORKFLOW.rsplit("/", 1)[1]
    answer = api.json(f"repos/{repository}/actions/workflows/{name}/runs?head_sha={commit}&event=push&branch=main&per_page=100")
    rows = answer.get("workflow_runs") if isinstance(answer, dict) else None
    if not isinstance(rows, list):
        raise tree_proof.Unreadable("the run listing did not answer a list")
    runs = [r for r in rows if r.get("head_sha") == commit and r.get("event") == "push" and r.get("head_branch") == "main"]
    if not runs:
        return f"no CI run of {commit}'s push to main exists. Release the commit a push to main ended at."
    newest = max(runs, key=lambda r: (str(r.get("run_started_at")), r["id"]))
    status, conclusion = newest.get("status"), newest.get("conclusion")
    if status != "completed":
        return f"the CI run of its push to main has not finished ({newest.get('html_url')}: {status}). Dispatch again once it is green."
    if conclusion != "success":
        return f"the CI run of its push to main ended `{conclusion}` ({newest.get('html_url')}). Fix it on main and release that commit."
    return None


def judge(api: tree_proof.Api, repository: str, repo: pathlib.Path = REPO, main: str = "origin/main") -> tuple[list[str], list[str]]:
    """`(refusals, what was read)` for HEAD of `repo`."""
    commit = tree_proof.git(repo, "rev-parse", "HEAD")
    refusals: list[str] = []
    r = subprocess.run(["git", "-C", str(repo), "merge-base", "--is-ancestor", commit, main], capture_output=True, text=True)
    if r.returncode == 1:
        return [f"{commit} is not on {main}. Only what main delivered is published."], []
    if r.returncode != 0:
        raise tree_proof.Unreadable(f"cannot place {commit} on {main}: {r.stderr.strip()}")
    said = [f"{commit} is on {main}"]

    why = push_run_refusal(api, repository, commit)
    if why:
        refusals.append(why)
    else:
        said.append("the CI run of its push to main is green")

    table = ci_reach.load_table(repo / ".github" / "ci-reach.toml")
    parent_tree = tree_proof.tree_of(repo, tree_proof.first_parent(repo))
    owed = ci_reach.questions(table, table.groups, parent_tree)
    tree = tree_proof.tree_of(repo)
    proven, read = tree_proof.proven(api, repository, WORKFLOW, tree, tree_proof.blob_of(repo, WORKFLOW))
    said += read
    missing = [q for q in owed if q not in proven]
    said.append(f"{len(owed) - len(missing)} of {len(owed)} question(s) proven for tree {tree}")
    if not owed:
        refusals.append("the reach table asks no question, so nothing was proven")
    if missing:
        refusals.append(
            f"no green run asked these of tree {tree}: {', '.join(missing)}. "
            f"Run `ci.yml` by hand on a branch at this commit (it asks everything), then dispatch again."
        )
    return refusals, said


def main() -> int:
    sys.stdout.reconfigure(newline="\n")
    repository = os.environ.get("GITHUB_REPOSITORY")
    if not repository:
        print("assert-proven-on-main: REFUSED — GITHUB_REPOSITORY is not set; this runs inside Actions", file=sys.stderr)
        return 1
    try:
        refusals, said = judge(tree_proof.GitHub(), repository)
    except (tree_proof.Unreadable, ci_reach.TableError) as exc:
        print(f"assert-proven-on-main: REFUSED — an unreadable proof is not a proof: {exc}", file=sys.stderr)
        return 1
    for line in said:
        print(f"  {line}")
    for line in refusals:
        print(f"assert-proven-on-main: REFUSED — {line}", file=sys.stderr)
    if refusals:
        return 1
    print("assert-proven-on-main: OK — this commit may be published")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
