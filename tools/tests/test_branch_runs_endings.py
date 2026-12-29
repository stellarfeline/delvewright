"""`validation/branch-runs.sh` says which endings the unwalked worlds would
reach and whether a walked world reaches each; an ending none reaches is red.

Docker and node are stubs, as in `test_branch_runs_keeps_bot_report.py`: the
stub bot walks every selected world to a pass, and node answers the selection.
"""

import json
import os
import shutil
import subprocess
from pathlib import Path

from test_branch_runs_keeps_bot_report import COPIED, DOCKER_STUB, REPO, _exe


def run(tmp_path: Path, worlds, selected, docker=DOCKER_STUB):
    """`worlds`: (id, path or None, endings)."""
    engine = tmp_path / "engine"
    for rel in COPIED:
        dst = engine / rel
        dst.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(REPO / rel, dst)
    out = tmp_path / "delve-output"
    (out / "validation").mkdir(parents=True)
    (out / "critical-path.json").write_text("{}\n")
    branches = [{"id": i, "chronicle": None, "path": p, "endings": e} for i, p, e in worlds]
    (out / "validation" / "branch-plan.json").write_text(json.dumps({"campaign_id": "c", "branches": branches}))
    stubs = tmp_path / "bin"
    stubs.mkdir()
    _exe(stubs / "docker", docker)
    _exe(stubs / "node", "#!/usr/bin/env bash\nprintf '%s\\n' " + " ".join(selected) + "\n")
    env = {**os.environ, "PATH": f"{stubs}{os.pathsep}{os.environ['PATH']}", "EULA": "TRUE", "DELVE_OUTPUT": str(out)}
    for k in ("DW_RUN_OUT", "DW_BOT_OUT", "DW_COMPOSE_PROJECT", "DELVEWRIGHT_BRANCHES"):
        env.pop(k, None)
    r = subprocess.run(
        ["bash", str(engine / "validation" / "branch-runs.sh"), "--project", "dw-c-e1"],
        cwd=tmp_path, env=env, capture_output=True, text=True,
    )
    merged = json.loads((engine / "validation" / "run-out" / "dw-c-e1" / "branch-runs.json").read_text())
    return r, {e["ending"]: e["state"] for e in merged["endings"]}


def test_an_unwalked_worlds_endings_are_named_with_the_walked_world_that_reaches_them(tmp_path):
    r, states = run(
        tmp_path,
        [("world/a", "a.json", ["ending/x"]), ("world/b", None, ["ending/x"]), ("world/c", None, [])],
        ["world/a"],
    )
    assert r.returncode == 0, r.stdout + r.stderr
    assert states == {"ending/x": "walked"}
    assert "would reach: ending/x (walked by world/a)" in r.stdout
    assert "would reach: no ending" in r.stdout
    assert "endings: 1 of 1 reached by a walked world; 0 left to another tier; 0 unreached" in r.stdout


def test_an_ending_only_an_unwalkable_world_reaches_is_red(tmp_path):
    r, states = run(
        tmp_path,
        [("world/a", "a.json", ["ending/x"]), ("world/b", None, ["ending/x", "ending/y"])],
        ["world/a"],
    )
    assert r.returncode == 1, r.stdout + r.stderr
    assert states == {"ending/x": "walked", "ending/y": "unreached"}
    assert "::error:: ending/y: no walked world reaches it — only world/b" in r.stdout


def test_an_ending_a_tier_left_out_is_that_tiers_to_walk(tmp_path):
    r, states = run(
        tmp_path,
        [("world/a", "a.json", ["ending/x"]), ("world/b", "b.json", ["ending/y"])],
        ["world/a"],
    )
    assert r.returncode == 0, r.stdout + r.stderr
    assert states == {"ending/x": "walked", "ending/y": "left-to-tier"}


def test_a_world_walked_to_a_fail_reaches_nothing(tmp_path):
    r, states = run(
        tmp_path,
        [("world/a", "a.json", ["ending/x"])],
        ["world/a"],
        DOCKER_STUB.replace('"passed":true', '"passed":false'),
    )
    assert r.returncode == 1, r.stdout + r.stderr
    assert states == {"ending/x": "unreached"}
