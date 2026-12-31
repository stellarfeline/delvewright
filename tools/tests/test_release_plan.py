"""What a release run owes (`tools/ci/release-plan.py`), with the registry and
GitHub answered from dictionaries."""

from __future__ import annotations

import importlib.util
import json
import pathlib
import subprocess
import sys

import pytest

TOOLS = pathlib.Path(__file__).resolve().parents[1]
_spec = importlib.util.spec_from_file_location("release_plan", TOOLS / "ci" / "release-plan.py")
rp = importlib.util.module_from_spec(_spec)
sys.modules[_spec.name] = rp
_spec.loader.exec_module(rp)

DSL, ENGINE, PLUGIN = "delvewright-dsl--v0.5.0", "delvec--v2.0.0", "delvewright--v3.0.0"
ALL = list(rp.LINES)


def git(repo, *args) -> str:
    return subprocess.run(["git", "-C", str(repo), *args], check=True, capture_output=True, text=True).stdout.strip()


@pytest.fixture
def world(tmp_path, monkeypatch):
    """A commit on `main` stating three versions, and an outside that has none."""
    repo = tmp_path / "repo"
    manifest = repo / rp.PLUGIN_MANIFEST
    manifest.parent.mkdir(parents=True)
    git(tmp_path, "init", "-q", "-b", "main", str(repo))
    manifest.write_text(json.dumps({"version": "3.0.0"}))
    (repo / "versions.toml").write_text('[engine]\nversion = "2.0.0"\ndsl_crate_version = "0.5.0"\n')
    git(repo, "add", "-A")
    git(repo, "commit", "-qm", "one")
    git(repo, "commit", "-q", "--allow-empty", "-m", "two")

    class World:
        pass

    w = World()
    w.repo, w.head, w.older = repo, git(repo, "rev-parse", "HEAD"), git(repo, "rev-parse", "HEAD~1")
    w.tags, w.states, w.served = {}, {}, False
    monkeypatch.setattr(rp.github_releases, "tag_commit", lambda _r, tag: w.tags.get(tag))
    monkeypatch.setattr(rp.github_releases, "state", lambda _r, tag: w.states.get(tag, "absent"))
    monkeypatch.setattr(rp.crates_index, "cksum", lambda _n, _v: "ab" if w.served else "")
    w.release = lambda tag, at: (w.tags.__setitem__(tag, at), w.states.__setitem__(tag, "published"))
    w.owed = lambda wanted=ALL: {ln.name: ln.commit for ln in rp.plan(repo, wanted, "o/r", "main")[0] if ln.owed}
    return w


def test_three_unreleased_versions_are_all_owed_at_this_commit(world):
    assert world.owed() == dict.fromkeys(ALL, world.head)


def test_a_released_line_is_not_owed_whichever_commit_carried_it(world):
    world.served = True
    world.release(DSL, world.older)
    world.release(PLUGIN, world.older)
    assert world.owed() == {"delvec": world.head}


def test_nothing_owed_is_refused(world):
    world.served = True
    for tag in (DSL, ENGINE, PLUGIN):
        world.release(tag, world.older)
    with pytest.raises(rp.Refused, match="nothing to release"):
        world.owed()


def test_an_engine_run_that_stopped_before_the_undraft_is_finished(world):
    world.served = True
    world.release(DSL, world.head)
    world.tags[ENGINE], world.states[ENGINE] = world.head, "draft"
    assert "delvec" in world.owed()


def test_an_engine_tag_at_another_commit_without_its_release_is_refused(world):
    world.tags[ENGINE], world.states[ENGINE] = world.older, "draft"
    with pytest.raises(rp.Refused, match="never moved"):
        world.owed()


def test_a_release_with_no_tag_is_refused(world):
    world.states[ENGINE] = "published"
    with pytest.raises(rp.Refused, match="no tag"):
        world.owed()


def test_the_format_crate_half_released_is_owed_at_the_commit_its_tag_names(world):
    world.served = True
    world.tags[DSL] = world.older
    assert world.owed()["delvewright-dsl"] == world.older


def test_a_format_tag_on_a_commit_stating_another_version_is_refused(world):
    (world.repo / "versions.toml").write_text('[engine]\nversion = "2.0.0"\ndsl_crate_version = "0.6.0"\n')
    git(world.repo, "commit", "-qam", "format moves")
    world.tags["delvewright-dsl--v0.6.0"] = world.older
    with pytest.raises(rp.Refused, match="0.5.0"):
        world.owed()


def test_an_engine_whose_format_crate_is_unreleased_needs_both_lines(world):
    with pytest.raises(rp.Refused, match="left out"):
        world.owed(["delvec"])
    assert set(world.owed(["delvec", "delvewright-dsl"])) == {"delvec", "delvewright-dsl"}


def test_a_line_left_out_is_not_released(world):
    assert set(world.owed(["delvewright"])) == {"delvewright"}


@pytest.mark.parametrize("wanted", [[], ["delvek"]])
def test_no_line_or_an_unknown_one_is_refused(world, wanted):
    with pytest.raises(rp.Refused):
        world.owed(wanted)


def test_a_commit_off_main_is_refused(world):
    git(world.repo, "checkout", "-q", "--detach")
    git(world.repo, "commit", "-q", "--allow-empty", "-m", "off")
    with pytest.raises(rp.Refused, match="not on main"):
        world.owed()


def test_a_lookup_that_binds_to_nothing_plans_nothing(world, monkeypatch):
    monkeypatch.setattr(rp.github_releases, "bind_test", lambda: (True, "ok"))
    monkeypatch.setattr(rp.crates_index, "bind_test", lambda: (False, "unbound"))
    assert rp.main(["--repo", str(world.repo), "--main", "main"]) == 2


def test_the_outputs_a_workflow_reads(world, monkeypatch, tmp_path):
    monkeypatch.setattr(rp.github_releases, "bind_test", lambda: (True, "ok"))
    monkeypatch.setattr(rp.crates_index, "bind_test", lambda: (True, "ok"))
    out = tmp_path / "out"
    assert rp.main(["--repo", str(world.repo), "--main", "main", "--lines", "delvewright", "--output", str(out)]) == 0
    got = dict(line.split("=", 1) for line in out.read_text().splitlines())
    assert (got["dsl"], got["engine"], got["plugin"]) == ("false", "false", "true")
    assert (got["plugin_tag"], got["plugin_commit"], got["dsl_served"]) == (PLUGIN, world.head, "false")
