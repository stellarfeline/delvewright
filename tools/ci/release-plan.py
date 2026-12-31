#!/usr/bin/env python3
"""What a release run at HEAD owes: which of the three lines, and at which tag.

This repository releases three things by name and version (ADR-0028): the format
crate `delvewright-dsl`, the engine `delvec`, the plugin `delvewright`. A commit
states a version of each. This asks the outside world which of them it already
has, and `release.yml` publishes the rest in that order: the engine pins the
format crate, the plugin pins the engine.

A LINE IS OWED when its version at HEAD is not fully released. A line is NOT
owed when its tag and its published Release exist (and, for the format crate,
crates.io serves the version). Everything between is judged here, before
anything is built:

- the engine or the plugin tagged at another commit with no published Release: a
  refusal, because a tag is never moved and that commit is the one to release;
- the engine tagged at HEAD, its Release still a draft: owed — the run that
  stopped there is finished by this one;
- a Release published with no tag: a refusal, the two disagree;
- the format crate tagged at an earlier `main` commit that states this version:
  owed at THAT commit;
- the engine asked for while the format crate it pins is owed and left out;
- nothing owed.

`--lines` narrows the run to the lines it names; a line left out is reported.

Usage:
  python3 tools/ci/release-plan.py [--lines "delvewright-dsl delvec delvewright"]
      [--repository OWNER/NAME] [--main REF] [--output FILE]

`--output` appends, per line (`dsl`, `engine`, `plugin`): `<line>=true|false`,
`<line>_version`, `<line>_tag`, `<line>_commit`; and `dsl_served=true|false`.
Exit 0 planned, 1 refused, 2 unreadable.
"""

from __future__ import annotations

import argparse
import json
import os
import pathlib
import subprocess
import sys
import tomllib
from dataclasses import dataclass

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "lib"))

import crates_index  # noqa: E402
import github_releases  # noqa: E402
import release_tags  # noqa: E402

REPO = pathlib.Path(__file__).resolve().parents[2]
PLUGIN_MANIFEST = ".claude/skills/delvewright/.claude-plugin/plugin.json"
# the line's name, and the word the workflow's outputs carry, in release order
LINES = {"delvewright-dsl": "dsl", "delvec": "engine", "delvewright": "plugin"}


class Refused(Exception):
    pass


@dataclass(frozen=True)
class Line:
    name: str
    version: str
    tag: str
    commit: str
    owed: bool
    why: str


def git(repo: pathlib.Path, *args: str) -> str:
    r = subprocess.run(["git", "-C", str(repo), *args], capture_output=True, text=True)
    if r.returncode != 0:
        raise Refused(f"`git {' '.join(args)}` failed: {r.stderr.strip()}")
    return r.stdout.strip()


def on_main(repo: pathlib.Path, commit: str, main: str) -> bool:
    return subprocess.run(["git", "-C", str(repo), "merge-base", "--is-ancestor", commit, main], capture_output=True).returncode == 0


def tagged_line(name: str, version: str, head: str, repository: str) -> Line:
    """The engine's or the plugin's state: released at one commit, or owed at HEAD."""
    tag = release_tags.tag_for(name, version)
    at = github_releases.tag_commit(repository, tag)
    state = github_releases.state(repository, tag)
    if at and state == "published":
        return Line(name, version, tag, at, False, f"released at {at[:12]}")
    if state == "published":
        raise Refused(f"{tag} has a published Release and no tag; the two disagree and this run settles neither")
    if at and at != head:
        raise Refused(
            f"{tag} exists at {at[:12]} and its Release is {state}. A tag is never moved: dispatch this "
            f"workflow at that commit, or move {name}'s version forward on main."
        )
    if at and name == "delvewright":
        raise Refused(
            f"{tag} is written at this commit and its Release is {state}: the run that wrote it stopped "
            f"between the two. Move the plugin's version forward on main."
        )
    return Line(name, version, tag, head, True, f"tag {'at this commit' if at else 'unborn'}, Release {state}")


def dsl_line(repo: pathlib.Path, version: str, head: str, repository: str, main: str) -> tuple[Line, bool]:
    """The format crate's state, and whether crates.io serves the version."""
    name = "delvewright-dsl"
    tag = release_tags.tag_for(name, version)
    served = bool(crates_index.cksum(name, version))
    at = github_releases.tag_commit(repository, tag)
    state = github_releases.state(repository, tag)
    if served and state == "published":
        return Line(name, version, tag, at or head, False, "served by crates.io, Release published"), served
    if at:
        stated = tomllib.loads(git(repo, "show", f"{at}:versions.toml"))["engine"]["dsl_crate_version"]
        if stated != version or not on_main(repo, at, main):
            raise Refused(f"tag {tag} exists at {at}, which states dsl_crate_version {stated!r} or is not on {main}")
    return Line(name, version, tag, at or head, True, f"crates.io {'serves it' if served else 'has no such version'}, Release {state}"), served


def plan(repo: pathlib.Path, wanted: list[str], repository: str, main: str) -> tuple[list[Line], bool]:
    unknown = [w for w in wanted if w not in LINES]
    if unknown or not wanted:
        raise Refused(f"--lines names {unknown or 'nothing'}; the lines are {', '.join(LINES)}")
    head = git(repo, "rev-parse", "HEAD")
    if not on_main(repo, head, main):
        raise Refused(f"{head} is not on {main}: only what main delivered is released")
    engine = tomllib.loads(git(repo, "show", "HEAD:versions.toml"))["engine"]
    plugin = json.loads(git(repo, "show", f"HEAD:{PLUGIN_MANIFEST}"))["version"]
    dsl, served = dsl_line(repo, engine["dsl_crate_version"], head, repository, main)
    lines = [dsl, tagged_line("delvec", engine["version"], head, repository), tagged_line("delvewright", plugin, head, repository)]
    if "delvec" in wanted and lines[1].owed and dsl.owed and dsl.name not in wanted:
        raise Refused(f"delvec {lines[1].version} pins {dsl.name} {dsl.version}, which is not released and was left out of --lines")
    chosen = [
        ln if ln.name in wanted or not ln.owed else Line(ln.name, ln.version, ln.tag, ln.commit, False, f"OWED, left out of --lines ({ln.why})")
        for ln in lines
    ]
    if not any(ln.owed for ln in chosen):
        raise Refused(
            "nothing to release: " + "; ".join(f"{ln.tag}: {ln.why}" for ln in chosen) + ". A new release needs a new version on main."
        )
    return chosen, served


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description="which of the three release lines a run at HEAD owes")
    ap.add_argument("--lines", default=" ".join(LINES))
    ap.add_argument("--repo", type=pathlib.Path, default=REPO)
    ap.add_argument("--repository", default=os.environ.get("GITHUB_REPOSITORY", "stellarfeline/delvewright"))
    ap.add_argument("--main", default="origin/main")
    ap.add_argument("--output", type=pathlib.Path)
    args = ap.parse_args(argv)
    sys.stdout.reconfigure(newline="\n")
    try:
        for ok, said in (github_releases.bind_test(), crates_index.bind_test()):
            print(f"  {said}")
            if not ok:
                print("release-plan: an absence cannot be believed from a lookup that binds to nothing", file=sys.stderr)
                return 2
        lines, served = plan(args.repo, args.lines.split(), args.repository, args.main)
    except Refused as exc:
        print(f"release-plan: REFUSED — {exc}", file=sys.stderr)
        return 1
    except (github_releases.Unreadable, release_tags.Refused, KeyError, ValueError) as exc:
        print(f"release-plan: cannot judge — {exc}", file=sys.stderr)
        return 2
    out = [f"dsl_served={'true' if served else 'false'}"]
    for ln in lines:
        key = LINES[ln.name]
        out += [f"{key}={'true' if ln.owed else 'false'}", f"{key}_version={ln.version}", f"{key}_tag={ln.tag}", f"{key}_commit={ln.commit}"]
        print(f"  {'RELEASE' if ln.owed else 'skip   '} {ln.tag}: {ln.why}")
    if args.output:
        with args.output.open("a", encoding="utf-8", newline="\n") as fh:
            fh.write("\n".join(out) + "\n")
    print(f"release-plan: {sum(ln.owed for ln in lines)} of {len(lines)} line(s) owed")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
