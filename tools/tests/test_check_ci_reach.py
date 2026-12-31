"""The CI reach filter (`tools/lib/ci_reach.py`) and its gate (`tools/ci/check-ci-reach.py`).

The filter decides which jobs a pull request skips, and a skip passes branch
protection, so each refusal of the gate is proven here by perturbing a COPY of the
live `ci.yml` or table toward the shape it refuses and watching it red. The live
tree itself is judged green once, which is the binding the CI step relies on.
"""

from __future__ import annotations

import importlib.util
import pathlib
import subprocess
import sys

import pytest

TOOLS = pathlib.Path(__file__).resolve().parents[1]
REPO = TOOLS.parent
WORKFLOW = REPO / ".github" / "workflows" / "ci.yml"
TABLE = REPO / ".github" / "ci-reach.toml"

sys.path.insert(0, str(TOOLS / "lib"))

import ci_reach  # noqa: E402

_spec = importlib.util.spec_from_file_location("check_ci_reach", TOOLS / "ci" / "check-ci-reach.py")
gate = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(gate)


def run_gate(capsys, workflow: pathlib.Path = WORKFLOW, table: pathlib.Path = TABLE) -> tuple[int, str]:
    code = gate.main(["--workflow", str(workflow), "--table", str(table), "--repo", str(REPO)])
    out = capsys.readouterr()
    return code, out.out + out.err


def perturbed(tmp_path: pathlib.Path, old: str, new: str, source: pathlib.Path = WORKFLOW) -> pathlib.Path:
    text = source.read_text(encoding="utf-8")
    assert text.count(old) == 1, f"the perturbation's anchor is not unique in {source.name}: {old!r}"
    dest = tmp_path / source.name
    dest.write_text(text.replace(old, new), encoding="utf-8")
    return dest


HARNESS_IF = "    if: needs.changes.outputs.harness == 'true'\n"


# ------------------------------------------------------------------- globs


@pytest.mark.parametrize(
    "glob, path, hit",
    [
        ("crates/**", "crates/delvec/src/main.rs", True),
        ("crates/**", "crates", False),
        ("crates/**", "cratesx/a", False),
        ("**", "README.md", True),
        ("**/*.json", "a.json", True),
        ("**/*.json", "gallery/x/y.json", True),
        ("**/*.json", "gallery/x/y.jsonl", False),
        ("tools/lib/*", "tools/lib/a.py", True),
        ("tools/lib/*", "tools/lib/x/a.py", False),
        ("Cargo.toml", "gallery/prefab-generator/Cargo.toml", False),
        ("**/Cargo.toml", "gallery/prefab-generator/Cargo.toml", True),
        ("docs/a?.md", "docs/ab.md", True),
        ("docs/a?.md", "docs/a/.md", False),
    ],
)
def test_glob_semantics(glob, path, hit):
    assert bool(ci_reach.glob_regex(glob).match(path)) is hit


def test_a_glob_with_a_partial_double_star_is_refused():
    with pytest.raises(ci_reach.TableError):
        ci_reach.glob_regex("crates/a**")


# ------------------------------------------------------------------ filter


def on(verdict: dict[str, str | None]) -> set[str]:
    return {g for g, why in verdict.items() if why}


def test_a_readme_change_reaches_only_the_whole_tree_readers():
    table = ci_reach.load_table()
    assert on(ci_reach.decide(table, "pull_request", ["README.md"])) == {
        "manifest",
        "dsl-crate-version",
        "tool-tests-tree",
        "docs",
        "line-endings",
    }


def test_a_compiler_source_change_reaches_everything_that_builds_the_crates():
    table = ci_reach.load_table()
    got = on(ci_reach.decide(table, "pull_request", ["crates/delvec/src/main.rs"]))
    assert {"rust", "publishable", "engine-shelf", "mecha-crosscheck", "zone-audit", "tool-tests", "gallery-pieces", "gallery-coverage", "gallery-views", "gallery-baseline", "tier2-validation"} <= got
    assert got.isdisjoint({"harness", "skin-tool"})


WHOLE_TREE_READERS = {"manifest", "dsl-crate-version", "tool-tests-tree", "docs", "line-endings"}


@pytest.mark.parametrize(
    "path",
    ["docs/reference/tools.md", "docs/ROADMAP.md", "docs/specs/README.md", "README.zh-CN.md"],
)
def test_a_document_no_narrow_job_reads_reaches_only_the_whole_tree_readers(path):
    """The docs-only pull request: no compile, and not the narrow tool tests."""
    table = ci_reach.load_table()
    assert on(ci_reach.decide(table, "pull_request", [path])) == WHOLE_TREE_READERS


def test_a_skill_page_change_asks_the_release_and_builds_nothing():
    table = ci_reach.load_table()
    page = ".claude/skills/delvewright/skills/new-delve/SKILL.md"
    assert on(ci_reach.decide(table, "pull_request", [page])) == WHOLE_TREE_READERS | {"pin-drift"}


def test_a_planner_tool_change_runs_its_tests_and_no_engine_build():
    table = ci_reach.load_table()
    got = on(ci_reach.decide(table, "pull_request", ["tools/planner/worktree-new.sh"]))
    assert {"tool-tests", "tool-tests-tree"} <= got
    assert got.isdisjoint({"rust", "publishable", "zone-audit", "mecha-crosscheck", "tier2-validation", "pin-drift"})


@pytest.mark.parametrize(
    "path, group",
    [
        ("docs/reference/compiler.md", "rust"),  # crates/delvec/tests/it/hand_camera.rs
        ("docs/reference/compiler.md", "tool-tests"),  # test_check_dw_codes.py, test_staging_gate.py
        ("docs/reference/dsl/diagnostic.md", "rust"),  # crates/delvec/tests/it/codes.rs runs check-dw-codes.py
        ("docs/reference/delvec/compiler/nav.md", "tool-tests"),  # test_check_dw_codes.py's live catalog
        ("tools/lib/dwcatalog.py", "rust"),  # check-dw-codes.py, run by crates/delvec/tests/it/codes.rs
        ("docs/playtest-findings.json", "tool-tests"),  # test_staging_gate.py
        ("tools/maintenance/probe-drowned-engagement.py", "rust"),  # engage.rs
        ("tools/creator/i18n-translate.py", "rust"),  # i18n_sidecar.rs, through write_sidecar.py
        ("tools/ci/check-publishable.sh", "publishable"),
        (".claude/skills/delvewright/skills/new-delve/versions.toml", "pin-drift"),
        ("crates/delvec/src/grammar/mod.rs", "zone-audit"),
        ("tools/lib/rcon.mjs", "harness"),  # harness/test/rejection.test.ts
    ],
)
def test_a_path_a_job_reads_reaches_it(path, group):
    table = ci_reach.load_table()
    assert ci_reach.decide(table, "pull_request", [path])[group] == path


@pytest.mark.parametrize("path", [".github/workflows/ci.yml", ".github/ci-reach.toml", "versions.toml", "Cargo.lock", "tools/lib/ci_reach.py"])
def test_what_every_job_reads_runs_every_job(path):
    table = ci_reach.load_table()
    assert on(ci_reach.decide(table, "pull_request", [path])) == set(table.groups)


def test_a_dispatch_runs_every_group():
    table = ci_reach.load_table()
    assert on(ci_reach.decide(table, "workflow_dispatch", None)) == set(table.groups)


def test_an_empty_change_reaches_nothing():
    table = ci_reach.load_table()
    assert on(ci_reach.decide(table, "pull_request", [])) == set()


def test_a_move_reaches_the_readers_of_the_old_path(tmp_path):
    def git(*args):
        subprocess.run(["git", "-C", str(tmp_path), *args], check=True, capture_output=True)

    git("init", "-q")
    git("config", "user.email", "t@example.invalid")
    git("config", "user.name", "t")
    (tmp_path / "harness").mkdir()
    (tmp_path / "harness" / "a.ts").write_text("export const a = 1;\n")
    git("add", "-A")
    git("commit", "-qm", "a")
    (tmp_path / "docs").mkdir()
    git("mv", "harness/a.ts", "docs/a.ts")
    git("commit", "-qm", "b")
    assert ci_reach.changed_paths("HEAD~1", "HEAD", tmp_path) == ["docs/a.ts", "harness/a.ts"]


def test_an_unreadable_diff_is_an_error_not_an_empty_change(tmp_path):
    subprocess.run(["git", "-C", str(tmp_path), "init", "-q"], check=True)
    with pytest.raises(ci_reach.TableError):
        ci_reach.changed_paths("deadbeef", "HEAD", tmp_path)


def test_the_cli_writes_one_output_line_per_group_and_the_questions_asked(capsys, tmp_path):
    asked = tmp_path / "asked"
    assert ci_reach.main(["groups", "--event", "workflow_dispatch", "--parent", "HEAD", "--asked", str(asked)]) == 0
    lines = capsys.readouterr().out.splitlines()
    table = ci_reach.load_table()
    assert lines == [f"{g}=true" for g in table.groups]
    said = asked.read_text(encoding="utf-8").splitlines()
    assert "caches" not in said and len(said) == len(table.groups) - 1
    assert f"gallery-baseline parent={ci_reach.tree_of('HEAD')}" in said


def test_a_push_without_its_parent_is_refused(capsys):
    assert ci_reach.main(["groups", "--event", "push"]) == 2


# -------------------------------------------------------------------- gate


def test_the_live_workflow_and_table_agree(capsys):
    code, out = run_gate(capsys)
    assert code == 0, out
    jobs = gate.load(WORKFLOW.read_text(encoding="utf-8"))["jobs"]
    assert f"{len(jobs) - 1} job(s) judged" in out


@pytest.mark.parametrize("event", ["push", "workflow_dispatch"])
def test_an_if_that_decides_by_the_event_is_refused(tmp_path, capsys, event):
    """The proven tree's job would run again, or a red one hide, on that event."""
    wf = perturbed(tmp_path, HARNESS_IF, f"    if: github.event_name == '{event}' || needs.changes.outputs.harness == 'true'\n")
    code, out = run_gate(capsys, wf)
    assert code == 1
    assert f"job `harness` runs on `{event}` with none of its groups on" in out


def test_an_if_that_drops_push_is_refused(tmp_path, capsys):
    wf = perturbed(tmp_path, HARNESS_IF, "    if: github.event_name != 'push' && needs.changes.outputs.harness == 'true'\n")
    code, out = run_gate(capsys, wf)
    assert code == 1
    assert "job `harness` does not run on `push` with its group `harness` on" in out


@pytest.mark.parametrize("group", ["dsl-crate-version", "manifest", "pin-drift", "tool-tests-tree"])
def test_a_job_asking_a_remote_under_a_group_a_push_may_skip_is_refused(tmp_path, capsys, group):
    text = TABLE.read_text(encoding="utf-8")
    head, name, tail = text.partition(f'name = "{group}"\n')
    line, _, rest = tail.partition("\n")
    assert name and line.startswith("outside = ")
    table = tmp_path / "ci-reach.toml"
    table.write_text(head + name + rest, encoding="utf-8")
    code, out = run_gate(capsys, table=table)
    assert code == 1
    assert "asks a remote" in out


def test_a_job_with_no_if_has_no_group(tmp_path, capsys):
    code, out = run_gate(capsys, perturbed(tmp_path, HARNESS_IF, ""))
    assert code == 1
    assert "job `harness` has no job-level `if`" in out
    assert "table group `harness` is read by no job" in out


def test_an_if_that_ignores_its_group_is_refused(tmp_path, capsys):
    wf = perturbed(tmp_path, HARNESS_IF, "    if: github.event_name == 'push'\n")
    code, out = run_gate(capsys, wf)
    assert code == 1
    assert "job `harness` reads no filter group" in out


def test_an_if_that_runs_on_every_pull_request_is_refused(tmp_path, capsys):
    wf = perturbed(
        tmp_path,
        HARNESS_IF,
        "    if: needs.changes.outputs.harness == 'true' || github.event_name == 'pull_request'\n",
    )
    code, out = run_gate(capsys, wf)
    assert code == 1
    assert "runs on `pull_request` with none of its groups on" in out


def test_a_function_call_is_refused_by_name(tmp_path, capsys):
    wf = perturbed(
        tmp_path,
        HARNESS_IF,
        "    if: always() && (needs.changes.outputs.harness == 'true')\n",
    )
    code, out = run_gate(capsys, wf)
    assert code == 1
    assert "`always(…)` is not evaluated" in out


def test_not_cancelled_is_evaluated_as_the_reach_condition_alone(tmp_path, capsys):
    wf = perturbed(
        tmp_path,
        HARNESS_IF,
        "    if: ${{ !cancelled() && (needs.changes.outputs.harness == 'true') }}\n",
    )
    code, out = run_gate(capsys, wf)
    assert code == 0, out


def test_a_group_no_job_reads_is_refused(tmp_path, capsys):
    text = TABLE.read_text(encoding="utf-8") + '\n[[group]]\nname = "orphan"\ninputs = [\n  { glob = "README.md", why = "t" },\n]\n'
    table = tmp_path / "ci-reach.toml"
    table.write_text(text, encoding="utf-8")
    code, out = run_gate(capsys, table=table)
    assert code == 1
    assert "table group `orphan` is read by no job" in out
    assert "table group `orphan` is not an output of `changes`" in out


def test_a_glob_that_binds_nothing_is_refused(tmp_path, capsys):
    table = perturbed(tmp_path, '{ glob = "tools/creator/skin/**",', '{ glob = "tools/skn/**",', source=TABLE)
    code, out = run_gate(capsys, table=table)
    assert code == 1
    assert "glob `tools/skn/**` matches no tracked file" in out


def test_an_all_set_that_misses_the_filter_is_refused(tmp_path, capsys):
    table = perturbed(
        tmp_path,
        '  { glob = "tools/lib/ci_reach.py", why = "the filter that decides every other group" },\n',
        "",
        source=TABLE,
    )
    code, out = run_gate(capsys, table=table)
    assert code == 1
    assert "`[all]` does not match `tools/lib/ci_reach.py`" in out


def test_a_filter_with_an_if_is_refused(tmp_path, capsys):
    wf = perturbed(
        tmp_path,
        "    name: changes (which jobs a pull request reaches)\n",
        "    name: changes (which jobs a pull request reaches)\n    if: github.event_name == 'pull_request'\n",
    )
    code, out = run_gate(capsys, wf)
    assert code == 1
    assert "`changes` has an `if`" in out


def test_a_missing_filter_output_is_refused(tmp_path, capsys):
    wf = perturbed(tmp_path, "      harness: ${{ steps.reach.outputs.harness }}\n", "")
    code, out = run_gate(capsys, wf)
    assert code == 1
    assert "table group `harness` is not an output of `changes`" in out


# --------------------------------------------------------- job-on-job needs


def test_the_live_workflow_judges_every_job_on_job_need(capsys):
    code, out = run_gate(capsys)
    assert code == 0, out
    jobs = gate.load(WORKFLOW.read_text(encoding="utf-8"))["jobs"]
    pairs = sum(1 for j in jobs.values() for d in gate.needs_of(j) if d != "changes")
    assert pairs > 0
    assert f"{pairs} job-on-job need(s)" in out


def test_a_needed_job_that_skips_a_consumers_group_is_refused(tmp_path, capsys):
    """The binary job forgets the gallery views' group: a views-only pull request
    would skip the binary job, so Actions would skip `gallery-views` with it."""
    wf = perturbed(tmp_path, " || needs.changes.outputs.gallery-views == 'true' || needs.changes.outputs.gallery-baseline == 'true' || needs.changes.outputs.tier2-validation", " || needs.changes.outputs.gallery-baseline == 'true' || needs.changes.outputs.tier2-validation")
    code, out = run_gate(capsys, wf)
    assert code == 1
    assert "job `gallery-views` needs `delvec-binary`, which does not run on a pull request that reaches `gallery-views`'s group `gallery-views`" in out


def test_a_need_of_a_job_that_does_not_exist_is_refused(tmp_path, capsys):
    wf = perturbed(
        tmp_path,
        "    needs: [changes, delvec-binary]\n    if: needs.changes.outputs.mecha-crosscheck == 'true'\n",
        "    needs: [changes, delvec-binaries]\n    if: needs.changes.outputs.mecha-crosscheck == 'true'\n",
    )
    code, out = run_gate(capsys, wf)
    assert code == 1
    assert "job `mecha-crosscheck` needs `delvec-binaries`, which is not a job in the workflow" in out


def test_a_pieces_job_that_skips_a_consumers_group_is_refused(tmp_path, capsys):
    """The pieces job forgets the baseline's group: a baseline-only pull request
    would skip `gallery-pieces`, so Actions would skip `gallery-baseline` with it."""
    wf = perturbed(
        tmp_path,
        " || needs.changes.outputs.gallery-views == 'true' || needs.changes.outputs.gallery-baseline == 'true' || needs.changes.outputs.gallery-bot == 'true' || needs.changes.outputs.rust == 'true' || needs.changes.outputs.gallery-trials == 'true' || needs.changes.outputs.caches == 'true'\n    runs-on",
        " || needs.changes.outputs.gallery-views == 'true' || needs.changes.outputs.gallery-bot == 'true' || needs.changes.outputs.rust == 'true' || needs.changes.outputs.gallery-trials == 'true' || needs.changes.outputs.caches == 'true'\n    runs-on",
    )
    code, out = run_gate(capsys, wf)
    assert code == 1
    assert "job `gallery-baseline` needs `gallery-pieces`, which does not run on a pull request that reaches `gallery-baseline`'s group `gallery-baseline`" in out


def test_a_baseline_job_that_skips_the_bots_group_is_refused(tmp_path, capsys):
    """The bot reads the manifests the baseline job measured (ADR-0034): a
    bot-only pull request that skipped `gallery-baseline` would skip the bot."""
    wf = perturbed(
        tmp_path,
        "    if: needs.changes.outputs.gallery-baseline == 'true' || needs.changes.outputs.gallery-bot == 'true'\n",
        "    if: needs.changes.outputs.gallery-baseline == 'true'\n",
    )
    code, out = run_gate(capsys, wf)
    assert code == 1
    assert "job `gallery-bot` needs `gallery-baseline`, which does not run on a pull request that reaches `gallery-bot`'s group `gallery-bot`" in out


def test_a_pieces_job_that_skips_the_rust_group_is_refused(tmp_path, capsys):
    """The cross-OS job reads the Linux gallery digest `gallery-pieces` writes:
    a rust-only pull request that skipped the pieces would skip that comparison."""
    wf = perturbed(
        tmp_path,
        " || needs.changes.outputs.gallery-bot == 'true' || needs.changes.outputs.rust == 'true' || needs.changes.outputs.gallery-trials == 'true' || needs.changes.outputs.caches == 'true'\n    runs-on",
        " || needs.changes.outputs.gallery-bot == 'true' || needs.changes.outputs.gallery-trials == 'true' || needs.changes.outputs.caches == 'true'\n    runs-on",
    )
    code, out = run_gate(capsys, wf)
    assert code == 1
    assert "job `determinism-cross-os` needs `gallery-pieces`, which does not run on a pull request that reaches `determinism-cross-os`'s group `rust`" in out


JAR_STEP = "      - name: the pinned client jar (one verified fetch)\n"
STEP_IF = "        if: ${{ needs.changes.outputs.rust == 'true' }}\n"


def test_a_matrix_job_gates_each_step_and_the_live_one_passes(capsys):
    code, out = run_gate(capsys)
    assert code == 0, out


def test_a_step_of_an_always_running_matrix_job_without_an_if_is_refused(tmp_path, capsys):
    wf = perturbed(tmp_path, JAR_STEP + STEP_IF, JAR_STEP)
    code, out = run_gate(capsys, wf)
    assert code == 1 and "`rust-partition` always runs" in out and "has none" in out, out


def test_a_step_of_an_always_running_matrix_job_that_ignores_its_group_is_refused(tmp_path, capsys):
    wf = perturbed(tmp_path, JAR_STEP + STEP_IF, JAR_STEP + "        if: ${{ github.event_name != 'pull_request' }}\n")
    code, out = run_gate(capsys, wf)
    assert code == 1 and "reads no filter group" in out, out


def test_a_step_that_runs_on_every_pull_request_is_refused(tmp_path, capsys):
    wf = perturbed(tmp_path, JAR_STEP + STEP_IF, JAR_STEP + "        if: ${{ !cancelled() }}\n")
    code, out = run_gate(capsys, wf)
    assert code == 1 and "reads no filter group" in out, out
