"""The staging gate reads what the bot performed beside the trial (spec-0150 §6.2).

The trial and the bot answer different questions of one play. The gate joins
each `plays` row of the critical path's run report and of each world run of
`--branch-runs` to the premise's state by the play's id, and takes it only when
the row's premise is the build's. Every cell of the table is driven here in both
directions (the verdict flipped on the same fixture), and every refusal is
tested by perturbing toward the vacuous shape: an empty record, a missing key,
a zero count.

The keys of a run's `plays` record the gate reads, and no others:
`on_path`, `performed`, `failed`; per row `play`, `premise`, `verdict`
(`performed` | `failed`) and, on a failed row, `finding.class`, `finding.step`,
`finding.says`. The path a record names is `critical-path.json` or the world's
`validation/<path>` of the branch plan; its `on_path` is the count of that
file's `perform` steps `of` a play.
"""

import hashlib
import json
import pathlib
import sys

import pytest

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from test_staging_gate_premises import (  # noqa: E402
    HASH_A,
    HASH_B,
    REASON,
    SCRIPT,
    gate,  # noqa: F401  (the module fixture)
    ledger_rows,
    premised,
    run,
    verdict,
)

BLADE = "play/the-blade-strikes"
BELL = "play/the-bell-rings"


def play_row(play, premise, v, cls="outcome", step=1, says="the condition did not come true"):
    row = {"play": play, "premise": premise, "verdict": v, "steps": []}
    if v == "failed":
        row["finding"] = {"class": cls, "judges": "x", "step": step, "says": says}
    return row


def record(rows, **over):
    doc = {
        "on_path": len(rows),
        "performed": sum(r["verdict"] == "performed" for r in rows),
        "failed": sum(r["verdict"] == "failed" for r in rows),
        "rows": rows,
    }
    doc.update(over)
    return doc


def write_path(path, plays):
    """An exported path holding one `perform` step of each play, and a verb's
    `perform` step and a `go`, which are no play."""
    steps = [{"action": "go"}, {"action": "perform", "of": {"verb": "reach", "id": "x"}}]
    steps += [{"action": "perform", "of": {"play": p, "premise": "x", "for": {}}} for p in plays]
    path.write_text(json.dumps({"format_version": 23, "steps": steps}))


def set_report(cmd, plays=None, **over):
    """Put a `plays` record into the run report the command presents."""
    path = pathlib.Path(cmd[cmd.index("--run-report") + 1])
    doc = json.loads(path.read_text())
    if plays is not None:
        doc["plays"] = plays
    doc.update(over)
    path.write_text(json.dumps(doc))


def scene(tmp_path, gate, pairs, *, ledger=(), report=None, path_plays=None):
    """A build stating `pairs`, with `ledger` rows, a critical path holding
    `path_plays` (every play by default) and a run report carrying `report`."""
    tree, cmd = premised(tmp_path, gate, pairs)
    ledger_rows(tmp_path, list(ledger))
    write_path(tree / "critical-path.json", [p for p, _ in pairs] if path_plays is None else path_plays)
    if report is not None:
        set_report(cmd, report)
    return tree, cmd


def green(play, h):
    return verdict(play, h, "green")


def red(play, h):
    return verdict(play, h, "red", code="DW1168", step=0, arm="then did not hold", message="no")


CELLS = [
    # (case, trial, bot verdict, admitted, in the refusal, not in it)
    ("tried and performed", "tried", "performed", True, [], ["premise", "bot failed"]),
    ("tried and failed", "tried", "failed", False, ["bot failed: `play/the-blade-strikes`", "outcome at step 1"], ["premise"]),
    ("red and performed", "red", "performed", False, ["premise red", "the bot performed it, and a performance clears no red"], ["bot failed"]),
    ("untried and performed", "untried", "performed", False, ["premise untried", "the bot performed it, and a performance tries no premise"], ["bot failed"]),
    ("red and failed", "red", "failed", False, ["premise red", "bot failed: `play/the-blade-strikes`"], ["clears no red"]),
    ("untried and failed", "untried", "failed", False, ["premise untried", "bot failed: `play/the-blade-strikes`"], ["tries no premise"]),
]


def cell_scene(tmp_path, gate, trial, bot):
    ledger = {"tried": [green(BLADE, HASH_A)], "red": [red(BLADE, HASH_A)], "untried": []}[trial]
    rows = [play_row(BLADE, HASH_A, bot)]
    return scene(tmp_path, gate, [(BLADE, HASH_A)], ledger=ledger, report=record(rows))


@pytest.mark.parametrize("case, trial, bot, admitted, present, absent", CELLS, ids=[c[0] for c in CELLS])
def test_each_cell_of_the_table(gate, tmp_path, case, trial, bot, admitted, present, absent):
    tree, cmd = cell_scene(tmp_path, gate, trial, bot)
    proc = run(cmd)
    assert (proc.returncode == 0) == admitted, proc.stderr
    for text in present:
        assert text in proc.stderr, (case, text, proc.stderr)
    for text in absent:
        assert text not in proc.stderr, (case, text, proc.stderr)
    assert (tree / "staging-admission.json").exists() == admitted
    # The count is printed on every run, admitted or refused.
    k, f = (1, 0) if bot == "performed" else (0, 1)
    assert f"plays: {k} performed, {f} failed of 1 stated, over 1 report(s)" in proc.stderr, proc.stderr


@pytest.mark.parametrize("trial", ["tried", "red", "untried"])
def test_the_bot_verdict_alone_moves_a_cell(gate, tmp_path, trial):
    """The same trial state, the bot's verdict flipped: the bot's reason appears
    and disappears with it (both directions of one cell)."""
    _, cmd_ok = cell_scene(tmp_path / "ok", gate, trial, "performed")
    _, cmd_bad = cell_scene(tmp_path / "bad", gate, trial, "failed")
    ok, bad = run(cmd_ok).stderr, run(cmd_bad).stderr
    assert "bot failed" not in ok and "bot failed" in bad


def test_a_red_trial_is_never_cleared_by_a_green_bot(gate, tmp_path):
    tree, cmd = cell_scene(tmp_path, gate, "red", "performed")
    assert run(cmd).returncode == 1
    assert not (tree / "staging-admission.json").exists()
    ledger = json.loads((tmp_path / "camp" / ".out" / "trial-ledger.json").read_text())
    assert [r["verdict"] for r in ledger["rows"]] == ["red"], "the gate never writes the ledger from a run report"


def test_a_failed_class_of_the_compiler_and_one_of_the_campaign_are_told_apart(gate, tmp_path):
    for cls, said in [("leg", "the engine's defect"), ("outcome", "the campaign's content"), ("yield", "the campaign's content")]:
        rows = [play_row(BLADE, HASH_A, "failed", cls=cls, step=2, says="step 2 left no stack")]
        _, cmd = scene(tmp_path / cls, gate, [(BLADE, HASH_A)], ledger=[green(BLADE, HASH_A)], report=record(rows))
        err = run(cmd).stderr
        assert f"{cls} at step 2" in err and said in err, err
        assert "step 2 left no stack" in err
        if cls != "leg":
            assert "the state the walk leaves, the input a client makes, or the server that ships" in err


def test_the_override_prints_one_line_a_refusal_and_the_token_counts(gate, tmp_path):
    rows = [play_row(BLADE, HASH_A, "failed"), play_row(BELL, HASH_B, "performed")]
    tree, cmd = scene(tmp_path, gate, [(BLADE, HASH_A), (BELL, HASH_B)], ledger=[green(BLADE, HASH_A)], report=record(rows))
    proc = run(cmd + ["--stage-anyway", REASON])
    assert proc.returncode == 0, proc.stderr
    over = [l for l in proc.stderr.splitlines() if l.lstrip().startswith("OVERRODE")]
    assert sum("bot failed: `play/the-blade-strikes`" in l for l in over) == 1, over
    assert sum("premise untried: `play/the-bell-rings`" in l and "tries no premise" in l for l in over) == 1, over
    assert len(over) == 2, over
    token = json.loads((tree / "staging-admission.json").read_text())
    assert token["proven"]["bot_plays"] == {
        "stated": 2, "performed": 1, "failed": 1, "unreached": 0, "reports": 1, "covers_every_path": True,
    }


def test_coverage_only_asks_none_of_it(gate, tmp_path):
    tree, cmd = cell_scene(tmp_path, gate, "red", "failed")
    camp, ledger = cmd[cmd.index("--campaign") + 1], cmd[cmd.index("--ledger") + 1]
    proc = run([sys.executable, str(SCRIPT), "--campaign", camp, "--build", str(tree), "--ledger", ledger, "--coverage-only"])
    assert proc.returncode == 0, proc.stderr
    assert "bot" not in proc.stderr and "plays:" not in proc.stderr
    assert not (tree / "staging-admission.json").exists()


# --- a record the gate cannot read ------------------------------------------------


def good_rows():
    return [play_row(BLADE, HASH_A, "performed")]


def _row_failed_without_class(d):
    d["rows"][0].update(verdict="failed", finding={"step": 1})
    d.update(performed=0, failed=1)


UNREADABLE = [
    ("an empty record", lambda d: d.clear(), "each of on_path, performed and failed is a count"),
    ("a missing count", lambda d: d.pop("failed"), "a missing one is unreadable, never zero"),
    ("a zero on_path against a path holding one", lambda d: d.update(on_path=0, performed=0), "path holds 1 `perform` step"),
    ("an on_path the path does not hold", lambda d: d.update(on_path=2, performed=2), "path holds 1 `perform` step"),
    ("counts that do not sum to on_path", lambda d: d.update(performed=0), "untraversed"),
    ("no rows list", lambda d: d.pop("rows"), "no `rows` list"),
    ("a row of another premise", lambda d: d["rows"][0].update(premise=HASH_B), "this build's is"),
    ("a row of a play the build does not state", lambda d: d["rows"][0].update(play="play/other"), "does not state"),
    ("a verdict that is neither word", lambda d: d["rows"][0].update(verdict="green"), "with verdict 'green'"),
    ("a failed row with no finding class", _row_failed_without_class, "carries no finding with a class"),
    ("rows that disagree with the counts", lambda d: d["rows"][0].update(verdict="failed", finding={"class": "leg"}), "its 1 row(s) say 0 performed and 1 failed"),
]


@pytest.mark.parametrize("case, mutate, said", UNREADABLE, ids=[u[0] for u in UNREADABLE])
def test_an_unreadable_record_refuses(gate, tmp_path, case, mutate, said):
    doc = record(good_rows())
    mutate(doc)
    tree, cmd = scene(tmp_path, gate, [(BLADE, HASH_A)], ledger=[green(BLADE, HASH_A)], report=doc)
    proc = run(cmd)
    assert proc.returncode == 1, (case, proc.stderr)
    assert said in proc.stderr, (case, proc.stderr)
    assert "bot plays: critical path" in proc.stderr
    over = run(cmd + ["--stage-anyway", REASON])
    assert over.returncode == 0 and "OVERRODE not proven completable: bot plays: critical path" in over.stderr


def test_the_unperturbed_record_is_admitted(gate, tmp_path):
    """The control of the table above: the same fixture, nothing perturbed."""
    _, cmd = scene(tmp_path, gate, [(BLADE, HASH_A)], ledger=[green(BLADE, HASH_A)], report=record(good_rows()))
    proc = run(cmd)
    assert proc.returncode == 0, proc.stderr


def test_a_report_with_no_plays_record_over_a_path_holding_plays_is_refused_never_read_as_zero(gate, tmp_path):
    _, cmd = scene(tmp_path, gate, [(BLADE, HASH_A)], ledger=[green(BLADE, HASH_A)], report=None)
    proc = run(cmd)
    assert proc.returncode == 1
    assert "carries no `plays` record and its path holds 1 `perform` step(s) of a play" in proc.stderr
    assert "plays: 0 performed, 0 failed of 1 stated, over 0 report(s)" in proc.stderr


def test_a_path_no_play_is_on_owes_no_record(gate, tmp_path):
    _, cmd = scene(tmp_path, gate, [(BLADE, HASH_A)], ledger=[green(BLADE, HASH_A)], report=None, path_plays=[])
    proc = run(cmd)
    assert proc.returncode == 0, proc.stderr
    assert "1 of 1 stated reached by no report; the reports do not cover every exported path (0 of 1)" in proc.stderr


def test_a_path_that_cannot_be_read_refuses_a_record_that_names_it(gate, tmp_path):
    tree, cmd = scene(tmp_path, gate, [(BLADE, HASH_A)], ledger=[green(BLADE, HASH_A)], report=record(good_rows()))
    (tree / "critical-path.json").unlink()
    err = run(cmd).stderr
    assert "bot plays: critical path" in err and "is not readable JSON" in err


def test_a_report_of_another_build_is_not_joined(gate, tmp_path):
    """The critical path's own refusal stands (another build); its plays are not joined."""
    _, cmd = scene(tmp_path, gate, [(BLADE, HASH_A)], ledger=[green(BLADE, HASH_A)], report=record([play_row(BLADE, HASH_A, "failed")]))
    set_report(cmd, build={"manifest_sha256": "0" * 64})
    err = run(cmd).stderr
    assert "another build" in err and "bot failed" not in err
    assert "over 0 report(s)" in err


# --- the plays no report reached ----------------------------------------------------


def test_a_play_no_report_reached_is_counted_and_refused_when_the_reports_cover_every_path(gate, tmp_path):
    pairs = [(BLADE, HASH_A), (BELL, HASH_B)]
    _, cmd = scene(
        tmp_path, gate, pairs, ledger=[green(BLADE, HASH_A), green(BELL, HASH_B)],
        report=record([play_row(BLADE, HASH_A, "performed")]), path_plays=[BLADE],
    )
    proc = run(cmd)
    assert proc.returncode == 1, proc.stderr
    assert "plays: 1 performed, 0 failed of 2 stated, over 1 report(s)" in proc.stderr
    assert "plays: 1 of 2 stated reached by no report; the reports cover every exported path (1 of 1)" in proc.stderr
    assert "reached by no report though the reports cover every exported path (`play/the-bell-rings`)" in proc.stderr


def world_scene(tmp_path, gate, *, critical, world, world_plays_on_path, with_world_record=True):
    pairs = [(BLADE, HASH_A), (BELL, HASH_B)]
    tree, cmd = scene(
        tmp_path, gate, pairs, ledger=[green(BLADE, HASH_A), green(BELL, HASH_B)],
        report=record(critical), path_plays=[r["play"] for r in critical],
    )
    (tree / "validation" / "branch-plan.json").write_text(json.dumps({
        "version": 1, "campaign_id": "c", "branches_unrealized": [],
        "branches": [{"id": "world/0", "chronicle": None, "endings": [], "path": "world-path-0.json"}],
    }))
    write_path(tree / "validation" / "world-path-0.json", world_plays_on_path)
    sha = hashlib.sha256((tree / "manifest.json").read_bytes()).hexdigest()
    row = {"branch": "world/0", "ran": True, "passed": True, "reason": None, "manifest_sha256": sha}
    if with_world_record:
        row["plays"] = world
    path = tmp_path / "branch-runs.json"
    path.write_text(json.dumps({"version": 1, "campaign_id": "c", "tier": "all", "branches": [row]}))
    return tree, cmd + ["--branch-runs", str(path)]


def test_the_critical_path_and_a_world_together_reach_every_play(gate, tmp_path):
    tree, cmd = world_scene(
        tmp_path, gate,
        critical=[play_row(BLADE, HASH_A, "performed")],
        world=record([play_row(BELL, HASH_B, "performed")]),
        world_plays_on_path=[BELL],
    )
    proc = run(cmd)
    assert proc.returncode == 0, proc.stderr
    assert "plays: 2 performed, 0 failed of 2 stated, over 2 report(s)" in proc.stderr
    assert json.loads((tree / "staging-admission.json").read_text())["proven"]["bot_plays"]["covers_every_path"] is True


def test_a_world_that_failed_a_play_refuses_naming_the_world(gate, tmp_path):
    _, cmd = world_scene(
        tmp_path, gate,
        critical=[play_row(BLADE, HASH_A, "performed")],
        world=record([play_row(BELL, HASH_B, "failed", cls="pick", step=3, says="the click lands on a stone")]),
        world_plays_on_path=[BELL],
    )
    err = run(cmd).stderr
    assert "bot failed: `play/the-bell-rings` in the world run `world/0`" in err
    assert "pick at step 3" in err and "the click lands on a stone" in err


def test_a_world_without_a_record_leaves_the_paths_uncovered(gate, tmp_path):
    """The critical path reached one play; the world holding the other carried no
    record. The reports do not cover every path, so the second play is counted and
    the world is refused for its missing record, not the play for being unreached."""
    _, cmd = world_scene(
        tmp_path, gate,
        critical=[play_row(BLADE, HASH_A, "performed")],
        world=None, world_plays_on_path=[BELL], with_world_record=False,
    )
    proc = run(cmd)
    assert proc.returncode == 1
    assert "world run `world/0`: the run carries no `plays` record and its path holds 1" in proc.stderr
    assert "the reports do not cover every exported path (1 of 2)" in proc.stderr
    assert "reached by no report though" not in proc.stderr


def test_a_world_record_whose_on_path_disagrees_with_its_world_path_is_refused(gate, tmp_path):
    _, cmd = world_scene(
        tmp_path, gate,
        critical=[play_row(BLADE, HASH_A, "performed")],
        world=record([play_row(BELL, HASH_B, "performed")]),
        world_plays_on_path=[BELL, BLADE],
    )
    err = run(cmd).stderr
    assert "world run `world/0`: the run states 1 play(s) on its path and the path holds 2" in err
