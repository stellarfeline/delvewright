"""A tree is proven once: the records (`tools/lib/tree_proof.py`), the push
filter that reads them (`tools/lib/ci_reach.py`), the guard that publishing
stands behind (`tools/ci/assert-proven-on-main.py`).

GitHub is a dictionary here, injected where the real API is. Each refusal starts
from the one state that IS a proof and changes one fact, so what reds is that
fact and nothing else.
"""

from __future__ import annotations

import importlib.util
import io
import json
import pathlib
import subprocess
import sys
import zipfile

import pytest

TOOLS = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(TOOLS / "lib"))

import ci_reach  # noqa: E402
import tree_proof as tp  # noqa: E402

_spec = importlib.util.spec_from_file_location("assert_proven", TOOLS / "ci" / "assert-proven-on-main.py")
guard = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(guard)

REPOSITORY = "o/r"
CI = guard.WORKFLOW


def git(repo: pathlib.Path, *args: str) -> str:
    return subprocess.run(["git", "-C", str(repo), *args], check=True, capture_output=True, text=True).stdout.strip()


class Api:
    """Artifacts, their zips and the runs, as GitHub answers them."""

    def __init__(self) -> None:
        self.artifacts: list[dict] = []
        self.runs: dict[int, dict] = {}
        self.zips: dict[int, bytes] = {}

    def add(self, run_id: int, record: dict, *, name: str | None = None, **run) -> None:
        self.artifacts.append(
            {"id": run_id * 10, "name": name or tp.artifact_name(record["tree"]), "expired": False, "workflow_run": {"id": run_id}}
        )
        buf = io.BytesIO()
        with zipfile.ZipFile(buf, "w") as zf:
            zf.writestr(tp.FILE, json.dumps(record))
        self.zips[run_id * 10] = buf.getvalue()
        self.runs[run_id] = {
            "id": run_id,
            "path": CI,
            "head_repository": {"full_name": REPOSITORY},
            "status": "completed",
            "conclusion": "success",
            "run_started_at": f"2030-01-01T00:00:{run_id:02d}Z",
            "html_url": f"https://example.invalid/{run_id}",
            **run,
        }

    def json(self, path: str):
        if "/actions/artifacts?" in path:
            name = path.split("name=")[1].split("&")[0]
            page = int(path.rsplit("page=", 1)[1])
            rows = [a for a in self.artifacts if a["name"] == name]
            return {"total_count": len(rows), "artifacts": rows[(page - 1) * tp.PER_PAGE : page * tp.PER_PAGE]}
        if "/actions/workflows/" in path:
            return {"workflow_runs": [r for r in self.runs.values() if r.get("event") == "push"]}
        return self.runs[int(path.rsplit("/", 1)[1])]

    def bytes(self, path: str) -> bytes:
        return self.zips[int(path.split("/")[-2])]


@pytest.fixture
def repo(tmp_path) -> pathlib.Path:
    """Two commits on `main`, with a workflow and a reach table of three groups."""
    r = tmp_path / "repo"
    (r / ".github" / "workflows").mkdir(parents=True)
    git(tmp_path, "init", "-q", "-b", "main", str(r))
    (r / CI).write_text("name: ci\n")
    why = 'inputs = [{ glob = "a.txt", why = "t" }]\n'
    (r / ".github" / "ci-reach.toml").write_text(
        '[all]\ninputs = [{ glob = "ci.yml", why = "t" }]\n'
        f'[[group]]\nname = "plain"\n{why}'
        f'[[group]]\nname = "remote"\noutside = "t"\n{why}'
        f'[[group]]\nname = "base"\nparent = "t"\n{why}'
        '[[group]]\nname = "caches"\nsaves = "t"\ninputs = [{ glob = "Cargo.lock", why = "t" }, { glob = "pin.toml", why = "t" }]\n'
    )
    (r / "a.txt").write_text("a\n")
    (r / "Cargo.lock").write_text('[[package]]\nname = "us"\nversion = "1.0.0"\n')
    git(r, "add", "-A")
    git(r, "commit", "-qm", "one")
    (r / "a.txt").write_text("b\n")
    git(r, "add", "-A")
    git(r, "commit", "-qm", "two")
    return r


def everything(repo: pathlib.Path) -> list[str]:
    return ["plain", "remote", f"base parent={tp.tree_of(repo, 'HEAD~1')}"]


def record(repo: pathlib.Path, asked: list[str] | None = None, **changed) -> dict:
    rec = tp.make_record(tp.tree_of(repo), CI, tp.blob_of(repo, CI), everything(repo) if asked is None else asked, {})
    return {**rec, **changed}


def proven(api: Api, repo: pathlib.Path, own: int | None = None) -> set[str]:
    return set(tp.proven(api, REPOSITORY, CI, tp.tree_of(repo), tp.blob_of(repo, CI), own)[0])


# ------------------------------------------------------------- the records


def test_a_green_run_of_the_same_tree_and_workflow_is_a_proof(repo):
    api = Api()
    api.add(1, record(repo, ["plain"]))
    assert proven(api, repo) == {"plain"}


def test_a_tree_one_byte_away_is_not_proven(repo):
    api = Api()
    api.add(1, record(repo))
    (repo / "a.txt").write_text("c\n")
    git(repo, "commit", "-qam", "one byte")
    assert proven(api, repo) == set()


def test_a_record_filed_under_this_tree_that_states_another_is_not_a_proof(repo):
    api = Api()
    api.add(1, record(repo, tree="0" * 40), name=tp.artifact_name(tp.tree_of(repo)))
    assert proven(api, repo) == set()


def test_a_record_of_another_revision_of_the_workflow_is_not_a_proof(repo):
    api = Api()
    api.add(1, record(repo, workflow_blob="0" * 40))
    assert proven(api, repo) == set()


@pytest.mark.parametrize(
    "run",
    [
        {"conclusion": "cancelled"},
        {"conclusion": "failure"},
        {"conclusion": "timed_out"},
        {"conclusion": "skipped"},
        {"status": "in_progress", "conclusion": None},
        {"path": ".github/workflows/other.yml"},
        {"head_repository": {"full_name": "fork/r"}},
        {"head_repository": None},
    ],
)
def test_a_run_that_is_not_this_workflow_ending_green_here_is_not_a_proof(repo, run):
    api = Api()
    api.add(1, record(repo), **run)
    assert proven(api, repo) == set()


def test_an_expired_record_is_not_a_proof(repo):
    api = Api()
    api.add(1, record(repo))
    api.artifacts[0]["expired"] = True
    assert proven(api, repo) == set()


def test_a_run_never_proves_itself(repo):
    api = Api()
    api.add(1, record(repo))
    assert proven(api, repo, own=1) == set()


def test_a_newer_red_withdraws_only_what_it_asked_and_a_cancelled_one_nothing(repo):
    api = Api()
    api.add(1, record(repo, ["plain", "remote"]))
    api.add(3, record(repo, ["plain", "remote"]), conclusion="cancelled")
    assert proven(api, repo) == {"plain", "remote"}
    api.add(2, record(repo, ["plain"]), conclusion="failure")
    assert proven(api, repo) == {"remote"}
    api.add(4, record(repo, ["plain"]))
    assert proven(api, repo) == {"plain", "remote"}


def test_every_page_of_records_is_read(repo):
    api = Api()
    for n in range(2, tp.PER_PAGE + 2):
        api.add(n, record(repo, ["remote"]), conclusion="cancelled")
    api.add(1, record(repo, ["plain"]))
    assert proven(api, repo) == {"plain"}


@pytest.mark.parametrize("payload", [b"not a zip", b""])
def test_a_record_that_does_not_parse_is_unreadable(repo, payload):
    api = Api()
    api.add(1, record(repo))
    api.zips[10] = payload
    with pytest.raises(tp.Unreadable):
        proven(api, repo)


def test_a_record_of_another_shape_is_unreadable(repo):
    api = Api()
    api.add(1, {**record(repo), "asked": "plain"})
    with pytest.raises(tp.Unreadable):
        proven(api, repo)


def test_an_unreadable_answer_proves_nothing_and_says_so(repo, tmp_path, monkeypatch, capsys):
    class Down(Api):
        def json(self, path):
            raise tp.Unreadable("503")

    monkeypatch.setattr(tp, "GitHub", Down)
    monkeypatch.setenv("GITHUB_REPOSITORY", REPOSITORY)
    out = tmp_path / "proven.json"
    assert tp.main(["--repo", str(repo), "ask", "--workflow", CI, "--out", str(out)]) == 0
    assert json.loads(out.read_text()) == {}
    assert "::warning::" in capsys.readouterr().err


def test_the_record_written_is_the_record_read(repo, tmp_path):
    asked = tmp_path / "asked"
    asked.write_text("plain\nremote\n")
    out = tmp_path / tp.FILE
    assert tp.main(["--repo", str(repo), "record", "--workflow", CI, "--asked-file", str(asked), "--carry", "k=v=w", "--out", str(out)]) == 0
    api = Api()
    api.add(1, json.loads(out.read_text()))
    answer, _ = tp.proven(api, REPOSITORY, CI, tp.tree_of(repo), tp.blob_of(repo, CI))
    assert set(answer) == {"plain", "remote"}
    assert answer["plain"].carries == {"k": "v=w"}


def test_the_first_parent_is_read_in_a_shallow_clone(repo, tmp_path):
    shallow = tmp_path / "shallow"
    git(tmp_path, "clone", "-q", "--depth=1", repo.as_uri(), str(shallow))
    assert tp.first_parent(shallow) == git(repo, "rev-parse", "HEAD~1")


# ---------------------------------------------------------- the push filter


def push(repo: pathlib.Path, proven_by: dict[str, str]) -> set[str]:
    table = ci_reach.load_table(repo / ".github" / "ci-reach.toml")
    changed = ci_reach.changed_paths("HEAD~1", "HEAD", repo)
    moved = {"caches": ci_reach.cache_input_changed(table, "caches", changed, "HEAD~1", "HEAD", repo)}
    on, by = ci_reach.decide_push(table, proven_by, ci_reach.tree_of("HEAD~1", repo), moved)
    assert not {g for g, why in on.items() if why} & set(by)
    return {g for g, why in on.items() if why}


def test_a_push_with_no_proof_runs_every_question(repo):
    assert push(repo, {}) == {"plain", "remote", "base"}


def test_a_push_skips_what_is_proven_and_never_what_depends_on_the_outside(repo):
    assert push(repo, {q: "run" for q in everything(repo)}) == {"remote"}


def test_a_group_the_pull_request_skipped_runs_on_the_push(repo):
    assert push(repo, {q: "run" for q in everything(repo) if q != "plain"}) == {"remote", "plain"}


def test_a_baseline_proven_against_another_parent_runs_again(repo):
    assert "base" in push(repo, {"plain": "run", "base": "run", f"base parent={'0' * 40}": "run"})


def commit(repo: pathlib.Path, path: str, text: str) -> None:
    (repo / path).write_text(text)
    git(repo, "add", "-A")
    git(repo, "commit", "-qm", path)


FETCHED = '[[package]]\nname = "dep"\nversion = "2.0.0"\nsource = "registry"\nchecksum = "{}"\n'


def test_the_cache_jobs_run_when_a_fetched_dependency_moves_and_not_for_our_own_version(repo):
    ours = '[[package]]\nname = "us"\nversion = "{}"\n'
    commit(repo, "Cargo.lock", ours.format("1.1.0"))
    assert "caches" not in push(repo, {})
    commit(repo, "Cargo.lock", ours.format("1.1.0") + FETCHED.format("aa"))
    assert "caches" in push(repo, {})
    commit(repo, "Cargo.lock", ours.format("1.2.0") + FETCHED.format("aa"))
    assert "caches" not in push(repo, {})
    commit(repo, "Cargo.lock", ours.format("1.2.0") + FETCHED.format("ab"))
    assert "caches" in push(repo, {})
    commit(repo, "pin.toml", "x = 1\n")
    assert "caches" in push(repo, {})


@pytest.mark.parametrize(
    "old, new",
    [('outside = "t"', 'outside = ""'), ('outside = "t"', 'outside = "t"\nsaves = "t"'), ('outside = "t"', 'other = "t"')],
)
def test_a_kind_without_a_reason_two_kinds_or_an_unknown_one_is_refused(repo, old, new):
    path = repo / ".github" / "ci-reach.toml"
    text = path.read_text()
    assert text.count(old) == 1
    path.write_text(text.replace(old, new))
    with pytest.raises(ci_reach.TableError):
        ci_reach.load_table(path)


# --------------------------------------------------------------- the guard


def released(repo: pathlib.Path) -> Api:
    """The state a release is allowed from: the pull request's run asked
    everything of this tree, and the push run on `main` is green."""
    api = Api()
    api.add(1, record(repo), event="pull_request", head_sha="f" * 40, head_branch="feature")
    api.add(2, record(repo, ["remote"]), event="push", head_sha=git(repo, "rev-parse", "HEAD"), head_branch="main")
    return api


def refusals(api: Api, repo: pathlib.Path) -> str:
    return "\n".join(guard.judge(api, REPOSITORY, repo, "main")[0])


def test_a_proven_commit_on_main_may_be_published(repo):
    refused, said = guard.judge(released(repo), REPOSITORY, repo, "main")
    assert refused == []
    assert any(line.startswith("3 of 3 question(s) proven") for line in said)


def test_a_commit_off_main_is_refused_whatever_ran_on_it(repo):
    git(repo, "checkout", "-q", "--detach")
    git(repo, "commit", "-q", "--allow-empty", "-m", "the same tree, off main")
    assert "is not on main" in refusals(released(repo), repo)


@pytest.mark.parametrize(
    "change, why",
    [
        ({"conclusion": "failure"}, "ended `failure`"),
        ({"conclusion": "cancelled"}, "ended `cancelled`"),
        ({"status": "in_progress", "conclusion": None}, "has not finished"),
        ({"head_branch": "release"}, "no CI run"),
        ({"head_sha": "0" * 40}, "no CI run"),
        ({"event": "workflow_dispatch"}, "no CI run"),
    ],
)
def test_the_push_run_must_be_this_commits_on_main_and_green(repo, change, why):
    api = released(repo)
    api.runs[2].update(change)
    assert why in refusals(api, repo)


def test_a_newer_red_push_run_outranks_an_older_green_one(repo):
    api = released(repo)
    api.add(3, record(repo, []), event="push", head_sha=git(repo, "rev-parse", "HEAD"), head_branch="main", conclusion="failure")
    assert "ended `failure`" in refusals(api, repo)


def test_a_question_nobody_asked_is_refused_though_every_run_is_green(repo):
    """The push run is green and skipped the question; so did the pull request."""
    api = released(repo)
    api.artifacts.pop(0)
    api.add(1, record(repo, [q for q in everything(repo) if q != "plain"]))
    assert "no green run asked these" in refusals(api, repo) and "plain" in refusals(api, repo)


def test_an_unreadable_api_is_a_refusal(repo, monkeypatch, capsys):
    class Down(Api):
        def json(self, path):
            raise tp.Unreadable("503")

    monkeypatch.setattr(guard.tree_proof, "GitHub", Down)
    monkeypatch.setenv("GITHUB_REPOSITORY", REPOSITORY)
    assert guard.main() == 1
    assert "REFUSED" in capsys.readouterr().err


def test_a_table_that_asks_nothing_is_refused(repo):
    path = repo / ".github" / "ci-reach.toml"
    head, sep, tail = path.read_text().partition('[[group]]\nname = "caches"')
    path.write_text(head.split("[[group]]")[0] + sep + tail)
    assert "asks no question" in refusals(released(repo), repo)
