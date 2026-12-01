"""`validation/branch-runs.sh` carries each world's `plays` record into the
merged `branch-runs.json` (spec-0150 §6), whole, on the row that world drove.

The bot's report is a stub here, as in `test_branch_runs_keeps_bot_report.py`:
the subject is what the merge keeps. A report with no `plays` record leaves the
key absent, never an empty one, so the staging gate can tell a run that states
no plays from a run that did not say.
"""

import json
import os
import shutil
import subprocess
from pathlib import Path

from test_branch_runs_keeps_bot_report import COPIED, DOCKER_STUB, NODE_STUB, REPO, _exe

PLAYS = {
    "on_path": 1,
    "performed": 0,
    "failed": 1,
    "rows": [{"play": "play/a", "premise": "ab" * 32, "verdict": "failed", "finding": {"class": "pick", "step": 2, "says": "x"}}],
}


def merge(tmp_path: Path, plays):
    engine = tmp_path / "engine"
    for rel in COPIED:
        dst = engine / rel
        dst.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(REPO / rel, dst)
    out = tmp_path / "delve-output"
    (out / "validation").mkdir(parents=True)
    (out / "critical-path.json").write_text("{}\n")
    (out / "validation" / "branch-plan.json").write_text(
        json.dumps({"campaign_id": "c", "branches": [{"id": "world/a", "chronicle": None, "endings": []}]})
    )
    report = {"build": {"manifest_sha256": "feed"}, "branches": {"tier": "all", "outcomes": [{"branch": "world/a", "ran": True, "passed": True}]}}
    if plays is not None:
        report["plays"] = plays
    stub = DOCKER_STUB.replace(
        """printf '{"build":{"manifest_sha256":"feed"},"branches":{"tier":"all","outcomes":[{"branch":"%s","ran":true,"passed":true}]}}\\n' \\
      "$DELVEWRIGHT_BRANCH" > "$out/run-report.json\"""",
        "cat > \"$out/run-report.json\" <<'JSON'\n" + json.dumps(report) + "\nJSON",
    )
    assert stub != DOCKER_STUB, "the stub's report line moved"
    stubs = tmp_path / "bin"
    stubs.mkdir()
    _exe(stubs / "docker", stub)
    _exe(stubs / "node", NODE_STUB)
    env = {**os.environ, "PATH": f"{stubs}{os.pathsep}{os.environ['PATH']}", "EULA": "TRUE", "DELVE_OUTPUT": str(out)}
    for k in ("DW_RUN_OUT", "DW_BOT_OUT", "DW_COMPOSE_PROJECT", "DELVEWRIGHT_BRANCHES"):
        env.pop(k, None)
    r = subprocess.run(
        ["bash", str(engine / "validation" / "branch-runs.sh"), "--project", "dw-c-p1"],
        cwd=tmp_path, env=env, capture_output=True, text=True,
    )
    assert r.returncode == 0, r.stdout + r.stderr
    merged = json.loads((engine / "validation" / "run-out" / "dw-c-p1" / "branch-runs.json").read_text())
    return merged["branches"][0]


def test_the_worlds_plays_record_is_carried_whole(tmp_path):
    row = merge(tmp_path, PLAYS)
    assert row["plays"] == PLAYS
    assert row["manifest_sha256"] == "feed"


def test_a_report_with_no_plays_record_leaves_the_key_absent(tmp_path):
    row = merge(tmp_path, None)
    assert "plays" not in row


def test_a_zero_record_is_carried_as_zero(tmp_path):
    zero = {"on_path": 0, "performed": 0, "failed": 0, "rows": []}
    assert merge(tmp_path, zero)["plays"] == zero
