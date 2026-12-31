r"""Guard: one tag grammar, and one release workflow that only a dispatch starts (ADR-0028 §1, §4).

Two halves. The grammar itself (`tools/lib/release_tags.py`): strict semver, the
three names, the `v<semver>` shape refused. And the WORKFLOW: `release.yml` is read
through the shared workflow parser and must start ONLY by `workflow_dispatch` —
merging and releasing are unrelated, so no push, no tag and no merge may start
it — and it derives every tag through the grammar rather than receiving one.
"""

from __future__ import annotations

import pathlib
import subprocess
import sys

import pytest

REPO = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "tools" / "lib"))

import release_tags  # noqa: E402
from workflow_yaml import load  # noqa: E402

WORKFLOWS = REPO / ".github" / "workflows"
RELEASE = WORKFLOWS / "release.yml"
# line -> the job that publishes it
PUBLISHING_JOBS = {"delvewright-dsl": "dsl", "delvec": "engine", "delvewright": "plugin"}


def _runs(*jobs: str) -> str:
    doc = load(RELEASE.read_text(encoding="utf-8"))
    return "\n".join(
        step["run"]
        for job in (doc["jobs"][j] for j in jobs or doc["jobs"])
        for step in job.get("steps", [])
        if isinstance(step, dict) and isinstance(step.get("run"), str)
    )


# -------------------------------------------------------------- the grammar --
@pytest.mark.parametrize(
    "tag,name,version",
    [
        ("delvec--v1.6.0", "delvec", "1.6.0"),
        ("delvewright-dsl--v0.26.0", "delvewright-dsl", "0.26.0"),
        ("delvewright--v1.4.3", "delvewright", "1.4.3"),
        ("delvewright--v10.0.12", "delvewright", "10.0.12"),
    ],
)
def test_the_grammar_reads_each_line(tag, name, version):
    assert release_tags.parse(tag) == (name, version)
    assert release_tags.tag_for(name, version) == tag
    assert release_tags.title(tag) == f"{name} {version}"


@pytest.mark.parametrize(
    "tag",
    [
        "v1.6.0",  # the pre-grammar shape (§7)
        "delvec-v1.6.0",
        "delvec/v1.6.0",
        "delvec--1.6.0",
        "delvec--v01.6.0",  # leading zero
        "delvec--v1.6",
        "delvec--v1.6.0-rc.1",  # prerelease (revisit trigger)
        "delvec--v1.6.0+build",
        "delvewright-plugin--v1.4.3",
        "Delvec--v1.6.0",
    ],
)
def test_the_grammar_refuses_everything_else(tag):
    with pytest.raises(release_tags.Refused):
        release_tags.parse(tag)


def test_a_legacy_tag_is_named_as_such():
    with pytest.raises(release_tags.Refused, match="pre-grammar"):
        release_tags.parse("v1.6.0")


def test_identity_refuses_a_tag_naming_another_version_or_line():
    assert release_tags.identity("delvec", "delvec--v1.6.0", "1.6.0") == "delvec--v1.6.0"
    with pytest.raises(release_tags.Refused, match="must be 'delvec--v1.6.0'"):
        release_tags.identity("delvec", "delvec--v1.5.0", "1.6.0")
    with pytest.raises(release_tags.Refused):
        release_tags.identity("delvec", "delvewright--v1.6.0", "1.6.0")
    with pytest.raises(release_tags.Refused):
        release_tags.identity("delvec", "v1.6.0", "1.6.0")


def test_previous_stays_on_its_own_line():
    tags = [
        "v1.4.0", "v1.5.0", "archive/bell-engine-r1",
        "delvec--v1.6.0", "delvec--v1.10.0",
        "delvewright--v1.4.3", "delvewright--v1.4.5",
        "delvewright-dsl--v0.24.0", "delvewright-dsl--v0.26.0",
    ]
    assert release_tags.previous("delvec--v1.6.0", tags) == "v1.5.0"
    assert release_tags.previous("delvec--v1.11.0", tags) == "delvec--v1.10.0"
    assert release_tags.previous("delvec--v1.7.0", tags) == "delvec--v1.6.0"
    assert release_tags.previous("delvewright--v1.4.5", tags) == "delvewright--v1.4.3"
    assert release_tags.previous("delvewright--v1.4.3", tags) is None
    assert release_tags.previous("delvewright-dsl--v0.26.0", tags) == "delvewright-dsl--v0.24.0"
    assert release_tags.previous("delvewright-dsl--v0.24.0", tags) is None


def test_the_cli_refuses_a_bare_v_tag_with_exit_1():
    result = subprocess.run(
        ["python3", str(REPO / "tools" / "lib" / "release_tags.py"), "identity", "delvec", "v1.6.0", "1.6.0"],
        capture_output=True, text=True,
    )
    assert result.returncode == 1, result.stdout + result.stderr
    assert "REFUSED" in result.stderr


# ------------------------------------------------------------- the triggers --
def test_a_release_starts_only_by_dispatch():
    """No push, tag or merge starts a release: `on` is `workflow_dispatch` alone.
    It takes the `main` commit whose tree states the versions it releases
    (default: the tip) and the lines it may release; no version is ever typed."""
    on = load(RELEASE.read_text(encoding="utf-8"))["on"]
    assert isinstance(on, dict) and sorted(on) == ["workflow_dispatch"], sorted(on)
    inputs = on["workflow_dispatch"]["inputs"]
    assert sorted(inputs) == ["commit", "lines"], inputs
    assert inputs["commit"]["default"] == "main"
    assert inputs["lines"]["default"].split() == list(PUBLISHING_JOBS), "the default leaves a line out, or out of order"


def test_every_tag_is_derived_through_the_grammar():
    assert "tools/ci/release-plan.py --lines" in _runs("plan")
    planner = (REPO / "tools" / "ci" / "release-plan.py").read_text(encoding="utf-8")
    assert planner.count("release_tags.tag_for(name, version)") == 2
    doc = load(RELEASE.read_text(encoding="utf-8"))
    for job in PUBLISHING_JOBS.values():
        tags = [s["with"]["tag"] for s in doc["jobs"][job]["steps"] if "write-release-tag" in str(s.get("uses", ""))]
        assert tags == [f"${{{{ needs.plan.outputs.{job}_tag }}}}"], (job, tags)


# ------------------------------------------------------------------ the notes --
def test_the_notes_are_judged_before_anything_builds_and_never_the_generated_list():
    """A Release's notes are the summary `release-notes.py` reads from the tree
    and judges, never GitHub's generated list of merged pull-request titles."""
    runs = _runs()
    assert "generate-notes" not in runs and "github_releases.py notes" not in runs
    plan = _runs("plan")
    assert "tools/ci/release-notes.py" in plan and '--repository "$GITHUB_REPOSITORY"' in plan
    for line in PUBLISHING_JOBS:
        assert f"write {line} " in plan, f"the plan judges no notes for {line}"
    doc = load(RELEASE.read_text(encoding="utf-8"))
    assert "plan" in doc["jobs"]["binaries"]["needs"]
    created = 0
    for job in doc["jobs"].values():
        for step in job["steps"]:
            for command in str(step.get("run", "")).split("\n"):
                if "gh release create" in command:
                    created += 1
                    assert "--notes-file notes/" in command, command
    assert created == len(PUBLISHING_JOBS)


@pytest.mark.parametrize("job", sorted(PUBLISHING_JOBS.values()))
def test_a_publishing_job_runs_only_behind_a_plan_that_owes_it(job):
    """`!cancelled()` lets a job run past a skipped neighbour, so its condition
    must itself name every result it stands on."""
    condition = load(RELEASE.read_text(encoding="utf-8"))["jobs"][job]["if"]
    assert "!cancelled()" in condition
    wanted = {
        "dsl": ["needs.plan.result == 'success'", "outputs.dsl == 'true'", "needs.shelf.result == 'success' || needs.plan.outputs.engine != 'true'"],
        "engine": ["needs.shelf.result == 'success'", "needs.dsl.result == 'success' || needs.plan.outputs.dsl != 'true'"],
        "plugin": ["needs.plan.result == 'success'", "outputs.plugin == 'true'", "needs.engine.result == 'success' || needs.plan.outputs.engine != 'true'"],
    }
    for clause in wanted[job]:
        assert clause in condition, clause


def test_no_workflow_starts_on_a_tag_push():
    """Every workflow in the directory, not only `release.yml`: a tag push starts
    nothing, so creating a release tag can never be what publishes."""
    judged = 0
    for path in sorted(WORKFLOWS.glob("*.yml")):
        doc = load(path.read_text(encoding="utf-8"))
        on = doc.get("on") if isinstance(doc, dict) else None
        judged += 1
        push = on.get("push") if isinstance(on, dict) else None
        assert not (isinstance(push, dict) and push.get("tags")), f"{path.name} starts on a tag push"
    assert judged >= 3, f"only {judged} workflow file(s) read"


# ---------------------------------------------------------------------------
# The one copy of this grammar that is NOT this module, and why it is allowed to
# exist: `scripts/fetch-delvec.py` ships inside the plugin and runs on a
# creator's machine before any engine checkout exists (ADR-0029 §1), so it
# cannot import a file that only arrives once the pin it is reading has been
# resolved. A copy nothing holds equal is two authorities, so this is what holds
# them: every input is put to both readings and they must answer the same.
# ---------------------------------------------------------------------------

SHIPPED = (
    REPO
    / ".claude"
    / "skills"
    / "delvewright"
    / "skills"
    / "new-delve"
    / "scripts"
    / "fetch-delvec.py"
)

GRAMMAR_INPUTS = (
    "delvec--v1.6.0",
    "delvec--v0.0.0",
    "delvec--v10.2.30",
    "delvec--v01.6.0",
    "delvec--v1.6",
    "delvec--v1.6.0-rc1",
    "delvec--v1.6.0+build",
    "v1.5.0",
    "delvewright--v1.4.3",
    "delvewright-dsl--v0.26.0",
    "main",
    "0" * 40,  # a 40-hex shape, not a revision: a real one here would be an unregistered pin
    "",
)


def _shipped_module():
    import importlib.util

    spec = importlib.util.spec_from_file_location("_shipped_fetch_delvec", SHIPPED)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def test_the_shipped_copy_of_the_grammar_answers_what_this_module_answers():
    shipped = _shipped_module()
    judged = 0
    for value in GRAMMAR_INPUTS:
        judged += 1
        try:
            theirs = shipped.tag_version(value)
        except shipped.Refusal:
            theirs = None
        try:
            name, version = release_tags.parse(value)
            ours = version if name == "delvec" else None
        except release_tags.Refused:
            ours = None
        assert theirs == ours, f"{value!r}: the page reads {theirs!r}, the engine {ours!r}"
    assert judged == len(GRAMMAR_INPUTS) and judged >= 13, judged


def test_the_shipped_copy_accepts_at_least_one_tag_and_refuses_at_least_one():
    """Not vacuous: a copy that refused everything would also agree everywhere."""
    shipped = _shipped_module()
    accepted = [v for v in GRAMMAR_INPUTS if _accepts(shipped, v)]
    refused = [v for v in GRAMMAR_INPUTS if not _accepts(shipped, v)]
    assert len(accepted) == 3, accepted
    assert len(refused) == 10, refused


def _accepts(shipped, value: str) -> bool:
    try:
        shipped.tag_version(value)
    except shipped.Refusal:
        return False
    return True
