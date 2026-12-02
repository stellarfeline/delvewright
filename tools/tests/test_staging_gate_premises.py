"""The staging gate holds a build's untried premises (spec-0147 §6, §8, §12).

A play a campaign states is one premise: the build takes it as true, and a
trial (spec-0149, `delvec trial`) holds it on the pinned game, its verdict kept
in the campaign's ledger at the plan's key. The gate refuses a build that holds
an untried or a red premise, in the place it refuses a build not proven
completable, one reason per premise; `--stage-anyway` overrides each on its own
line and the token counts each state. Every direction is driven here: a premise
refuses, no premise admits, the override prints each, a record the gate cannot
read refuses, a green row at the key admits, a red one refuses naming its code
and step, and each case of the ledger has exactly one state. The agreement of
`premise_state` with `delvec trial --status` is held by
`crates/delvec/tests/it/trial_command.rs`.
"""

import hashlib
import importlib.util
import json
import pathlib
import subprocess
import sys

import pytest

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from test_staging_gate import BOUND_ROW, SCRIPT, live_codes, make_campaign, manifest, proofs  # noqa: E402

HASH_A = "a1" * 32
HASH_B = "b2" * 32
REASON = "a deliberate look at one beat, not a QC round"


@pytest.fixture(scope="module")
def gate():
    spec = importlib.util.spec_from_file_location("staging_gate_premises", SCRIPT)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def row(play, premise, rests=("obj/the-blade-strikes",)):
    return {
        "id": play,
        "premise": premise,
        "rests_on": list(rests),
        "performances": [],
        "steps": [{"do": "strike-body", "granted": False}],
        "sha256": hashlib.sha256(play.encode()).hexdigest(),
    }


def record(rows):
    return {"stated": len(rows), "plays": rows}


def subject(tmp_path, gate, *, plays=None, owed=True, raw=None):
    """A build whose manifest lists (`owed`) or lacks the code set of the spec,
    holding `plays` as its `validation/plays.json` (`raw` writes the bytes as
    given), beside a campaign and a ledger that every other gate admits."""
    codes = set(live_codes())
    codes = codes | gate.PLAYS_CODES if owed else codes - gate.PLAYS_CODES
    tree = tmp_path / "out"
    (tree / "validation").mkdir(parents=True, exist_ok=True)
    (tree / "manifest.json").write_text(manifest(codes=sorted(codes), outputs={"a": "b"}))
    if raw is not None:
        (tree / "validation" / "plays.json").write_text(raw)
    elif plays is not None:
        (tree / "validation" / "plays.json").write_text(json.dumps(plays))
    camp = make_campaign(tmp_path, objectives=[{"type": "interact"}])
    ledger = tmp_path / "led.json"
    ledger.write_text(json.dumps({"findings": [dict(BOUND_ROW, id="ok")]}))
    base = [sys.executable, str(SCRIPT), "--campaign", str(camp), "--build", str(tree), "--ledger", str(ledger)]
    # The record is this fixture's to write or to leave absent: `proofs` would
    # otherwise write the zero record into a tree the test means to hold none.
    return tree, base + proofs(tree, plays=False)


def run(cmd):
    return subprocess.run(cmd, capture_output=True, text=True)


def test_a_build_holding_one_premise_is_refused_with_a_green_run_report(gate, tmp_path):
    tree, cmd = subject(tmp_path, gate, plays=record([row("play/the-blade-strikes", HASH_A)]))
    proc = run(cmd)
    assert proc.returncode == 1, proc.stderr
    assert "premise untried: `play/the-blade-strikes`" in proc.stderr, proc.stderr
    assert HASH_A in proc.stderr
    assert "obj/the-blade-strikes" in proc.stderr, "the refusal names what rests on the premise"
    assert "not proven completable" in proc.stderr
    assert not (tree / "staging-admission.json").exists()


def test_the_same_build_with_no_premise_is_admitted_and_the_token_counts_zero(gate, tmp_path):
    tree, cmd = subject(tmp_path, gate, plays=record([]))
    proc = run(cmd)
    assert proc.returncode == 0, proc.stderr
    token = json.loads((tree / "staging-admission.json").read_text())
    assert token["proven"]["premises"] == {
        "stated": 0,
        "tried": 0,
        "red": 0,
        "untried": 0,
        "plays_sha256": hashlib.sha256((tree / "validation" / "plays.json").read_bytes()).hexdigest(),
        "plan_sha256": None,
        "ledger_sha256": None,
    }
    assert token["overridden"] is False


def test_the_override_prints_each_premise_on_its_own_line_and_the_token_records_them(gate, tmp_path):
    tree, cmd = subject(
        tmp_path,
        gate,
        plays=record([row("play/the-blade-strikes", HASH_A), row("play/the-bell-rings", HASH_B, ("trigger/the-bell",))]),
    )
    proc = run(cmd + ["--stage-anyway", REASON])
    assert proc.returncode == 0, proc.stderr
    lines = [l for l in proc.stderr.splitlines() if l.lstrip().startswith("OVERRODE")]
    mine = [l for l in lines if "premise untried" in l]
    assert len(mine) == 2, proc.stderr
    assert "`play/the-blade-strikes`" in mine[0] and HASH_A in mine[0]
    assert "`play/the-bell-rings`" in mine[1] and HASH_B in mine[1]
    token = json.loads((tree / "staging-admission.json").read_text())
    assert token["overridden"] is True
    assert sum("premise untried" in r for r in token["override"]["refusals"]) == 2
    assert token["proven"]["premises"]["stated"] == 2
    assert token["proven"]["premises"]["tried"] == 0
    assert token["proven"]["premises"]["untried"] == 2
    assert len(token["proven"]["premises"]["plays_sha256"]) == 64


def test_a_premise_refusal_stands_beside_the_other_proofs_and_does_not_hide_them(gate, tmp_path):
    tree, cmd = subject(tmp_path, gate, plays=record([row("play/the-blade-strikes", HASH_A)]))
    # No ladder run is presented: the build is refused for that and for the premise.
    i = cmd.index("--run-report")
    proc = run(cmd[:i] + cmd[i + 2 :])
    assert proc.returncode == 1
    assert "no bot ladder run report was presented" in proc.stderr
    assert "premise untried" in proc.stderr


def test_a_build_of_this_code_set_with_no_record_is_refused_never_read_as_zero(gate, tmp_path):
    tree, cmd = subject(tmp_path, gate, plays=None)
    proc = run(cmd)
    assert proc.returncode == 1, proc.stderr
    assert "validation/plays.json is absent" in proc.stderr
    assert "never read as zero premises" in proc.stderr
    assert not (tree / "staging-admission.json").exists()
    # The override lists it like any other refusal.
    tree2, cmd2 = subject(tmp_path / "o", gate, plays=None)
    proc = run(cmd2 + ["--stage-anyway", REASON])
    assert proc.returncode == 0, proc.stderr
    assert "OVERRODE not proven completable: premises: validation/plays.json is absent" in proc.stderr
    token = json.loads((tree2 / "staging-admission.json").read_text())
    assert "premises" not in token["proven"], "nothing was read, so nothing is recorded as read"


def test_an_engine_that_never_wrote_the_record_is_not_asked_for_one(gate, tmp_path):
    tree, cmd = subject(tmp_path, gate, plays=None, owed=False)
    proc = run(cmd)
    assert proc.returncode == 0, proc.stderr
    token = json.loads((tree / "staging-admission.json").read_text())
    assert "premises" not in token["proven"]


@pytest.mark.parametrize(
    "mutate, said",
    [
        (lambda d: d.update(stated=3), "states 3 play(s) and lists 1 row(s)"),
        (lambda d: d.pop("plays"), "has no `plays` list"),
        (lambda d: d["plays"][0].update(premise="abc"), "64-digit premise hash"),
        (lambda d: d["plays"][0].pop("id"), "names no play id"),
        (lambda d: d["plays"].append(dict(d["plays"][0])) or d.update(stated=2), "lists `play/the-blade-strikes` twice"),
    ],
)
def test_a_record_the_gate_cannot_read_refuses(gate, tmp_path, mutate, said):
    doc = record([row("play/the-blade-strikes", HASH_A)])
    mutate(doc)
    tree, cmd = subject(tmp_path, gate, plays=doc)
    proc = run(cmd)
    assert proc.returncode == 1, proc.stderr
    assert said in proc.stderr, proc.stderr
    assert not (tree / "staging-admission.json").exists()


def test_a_record_that_is_not_json_refuses(gate, tmp_path):
    tree, cmd = subject(tmp_path, gate, raw="{ not json")
    proc = run(cmd)
    assert proc.returncode == 1, proc.stderr
    assert "validation/plays.json is not readable JSON" in proc.stderr


def test_coverage_only_does_not_ask_for_premises(gate, tmp_path):
    """The gallery, which holds premises and is never staged, is judged by its
    ledger of findings alone (`check-gallery-stageable.py`)."""
    tree, cmd = subject(tmp_path, gate, plays=record([row("play/the-blade-strikes", HASH_A)]))
    camp = cmd[cmd.index("--campaign") + 1]
    ledger = cmd[cmd.index("--ledger") + 1]
    proc = run([sys.executable, str(SCRIPT), "--campaign", camp, "--build", str(tree), "--ledger", ledger, "--coverage-only"])
    assert proc.returncode == 0, proc.stderr
    assert "premise" not in proc.stderr


def canonical_sha(value):
    """The canonical form `dsl::canonical` writes, hashed (keys sorted, two
    spaces, non-ASCII raw, one trailing newline)."""
    text = json.dumps(value, sort_keys=True, indent=2, ensure_ascii=False) + "\n"
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


def seal(row):
    row = {k: v for k, v in row.items() if k != "sha256"}
    row["sha256"] = canonical_sha(row)
    return row


def key_of(premise):
    return hashlib.sha256(("key:" + premise).encode()).hexdigest()


def plan(rows):
    """A trial plan with one trial per `(play, premise)`, its key derived from
    the premise, each step said as the document writes it."""
    return {
        "stated": len(rows),
        "trials": [
            {
                "play": play,
                "premise": premise,
                "key": key_of(premise),
                "steps": [{"do": "hold", "says": "hold minecraft:stick"}, {"do": "use-item", "says": "use-item minecraft:axolotl_bucket"}],
            }
            for play, premise in rows
        ],
    }


def ledger_rows(tmp_path, rows, raw=None):
    """The campaign's ledger beside the gate's campaign (`camp/`)."""
    path = tmp_path / "camp" / ".out" / "trial-ledger.json"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(raw if raw is not None else json.dumps({"rows": rows}))


def verdict(play, premise, v, key=None, **more):
    return seal({"play": play, "premise": premise, "key": key or key_of(premise), "verdict": v, **more})


def premised(tmp_path, gate, pairs):
    tree, cmd = subject(tmp_path, gate, plays=record([row(p, h) for p, h in pairs]))
    (tree / "validation" / "trial-plan.json").write_text(json.dumps(plan(pairs)))
    return tree, cmd


def test_a_green_row_at_the_key_admits_and_the_token_counts_each_state(gate, tmp_path):
    tree, cmd = premised(tmp_path, gate, [("play/the-blade-strikes", HASH_A)])
    ledger_rows(tmp_path, [verdict("play/the-blade-strikes", HASH_A, "green")])
    proc = run(cmd)
    assert proc.returncode == 0, proc.stderr
    token = json.loads((tree / "staging-admission.json").read_text())
    p = token["proven"]["premises"]
    assert (p["stated"], p["tried"], p["red"], p["untried"]) == (1, 1, 0, 0)
    assert p["plan_sha256"] == hashlib.sha256((tree / "validation" / "trial-plan.json").read_bytes()).hexdigest()
    assert p["ledger_sha256"] == hashlib.sha256((tmp_path / "camp" / ".out" / "trial-ledger.json").read_bytes()).hexdigest()


def test_a_red_row_at_the_key_refuses_naming_the_code_and_the_step(gate, tmp_path):
    tree, cmd = premised(tmp_path, gate, [("play/the-blade-strikes", HASH_A)])
    ledger_rows(
        tmp_path,
        [verdict("play/the-blade-strikes", HASH_A, "red", code="DW1168", step=1, arm="then did not hold in its window", message="Expected #latch dw.trial to match 1, but got 2")],
    )
    proc = run(cmd)
    assert proc.returncode == 1, proc.stderr
    line = next(l for l in proc.stderr.splitlines() if "premise red" in l)
    assert "`play/the-blade-strikes`" in line and "DW1168" in line, line
    assert "steps/1: use-item minecraft:axolotl_bucket" in line, line
    assert "never by running the trial again" in line
    assert not (tree / "staging-admission.json").exists()
    # The override prints the red premise on its own line; the token counts it.
    proc = run(cmd + ["--stage-anyway", REASON])
    assert proc.returncode == 0, proc.stderr
    over = [l for l in proc.stderr.splitlines() if l.lstrip().startswith("OVERRODE") and "premise red" in l]
    assert len(over) == 1, proc.stderr
    p = json.loads((tree / "staging-admission.json").read_text())["proven"]["premises"]
    assert (p["tried"], p["red"], p["untried"]) == (0, 1, 0)


def test_a_red_premise_stands_under_a_green_run_report_and_is_not_asked_under_coverage_only(gate, tmp_path):
    tree, cmd = premised(tmp_path, gate, [("play/the-blade-strikes", HASH_A)])
    ledger_rows(tmp_path, [verdict("play/the-blade-strikes", HASH_A, "red", code="DW1169", step=0)])
    assert "premise red" in run(cmd).stderr
    camp = cmd[cmd.index("--campaign") + 1]
    ledger = cmd[cmd.index("--ledger") + 1]
    proc = run([sys.executable, str(SCRIPT), "--campaign", camp, "--build", str(tree), "--ledger", ledger, "--coverage-only"])
    assert proc.returncode == 0, proc.stderr
    assert "premise" not in proc.stderr


@pytest.mark.parametrize(
    "case, ledger, want",
    [
        ("no row", [], "untried"),
        ("a green row at the key", [verdict("play/the-blade-strikes", HASH_A, "green")], "tried"),
        ("a red row at the key", [verdict("play/the-blade-strikes", HASH_A, "red", code="DW1170")], "red"),
        ("a green row at another key", [verdict("play/the-blade-strikes", HASH_A, "green", key="c3" * 32)], "untried"),
        ("a row whose own hash does not hold", [dict(verdict("play/the-blade-strikes", HASH_A, "green"), verdict="green ")], "untried"),
        ("an unreadable ledger", None, "untried"),
    ],
)
def test_each_ledger_case_has_one_state(gate, tmp_path, case, ledger, want):
    tree, _ = premised(tmp_path, gate, [("play/the-blade-strikes", HASH_A), ("play/the-bell-rings", HASH_B)])
    ledger_rows(tmp_path, ledger or [], raw="{ not json" if ledger is None else None)
    reasons, proven = gate.premise_refusals(tree, tmp_path / "camp")
    assert proven[want] >= 1, (case, proven)
    assert proven["untried"] + proven["tried"] + proven["red"] == 2
    # The second play has no row in any case: it stays untried.
    assert sum("`play/the-bell-rings`" in r for r in reasons) == 1
    if case == "an unreadable ledger":
        assert any("is unreadable" in r for r in reasons), reasons


def test_a_plan_row_of_another_premise_is_untried(gate, tmp_path):
    """A plan written for another premise cannot carry this one's verdict."""
    tree, _ = premised(tmp_path, gate, [("play/the-blade-strikes", HASH_A)])
    doc = plan([("play/the-blade-strikes", HASH_B)])
    (tree / "validation" / "trial-plan.json").write_text(json.dumps(doc))
    ledger_rows(tmp_path, [verdict("play/the-blade-strikes", HASH_B, "green")])
    _, proven = gate.premise_refusals(tree, tmp_path / "camp")
    assert proven["untried"] == 1 and proven["tried"] == 0


def world_writes(tree, frames):
    """The build's world-write ledger (spec-0148 §13), stating `frames`
    declared frames, every one bounded and unproven."""
    rows = [{"function": f"content/function/f{i}.mcfunction", "standing": "bounded", "proven": False} for i in range(frames)]
    (tree / "validation" / "world-writes.json").write_text(
        json.dumps({"bounded": {"declared_frames": frames, "unproven": frames}, "frames": rows})
    )


def test_a_frame_is_no_premise_and_the_gate_reads_neither_beside_the_other(gate, tmp_path):
    """**The premise states beside the world-write ledger** (spec-0148 §3.1,
    §15; spec-0149 §9): a frame a campaign declares is the author's word and
    is printed unproven by the build; no trial holds it, since a trial
    watches the cells around a play's steps and not a frame. The gate
    admits a build with a declared frame and no premise, and refuses a build
    with an untried premise for the premise alone, the frame named nowhere."""
    tree, cmd = subject(tmp_path / "frame", gate, plays=record([]))
    world_writes(tree, 2)
    proc = run(cmd)
    assert proc.returncode == 0, proc.stderr
    token = json.loads((tree / "staging-admission.json").read_text())
    assert token["proven"]["premises"]["stated"] == 0
    assert "world-writes" not in proc.stderr and "unproven" not in proc.stderr, proc.stderr

    tree, cmd = subject(tmp_path / "both", gate, plays=record([row("play/the-blade-strikes", HASH_A)]))
    world_writes(tree, 2)
    proc = run(cmd)
    assert proc.returncode == 1, proc.stderr
    refusals = [l for l in proc.stderr.splitlines() if "premise" in l]
    assert any("premise untried: `play/the-blade-strikes`" in l for l in refusals), proc.stderr
    assert "world-writes" not in proc.stderr and "unproven" not in proc.stderr, proc.stderr
