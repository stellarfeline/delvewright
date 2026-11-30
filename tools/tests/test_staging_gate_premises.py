"""The staging gate holds a build's untried premises (spec-0147 §6, §8, §12).

A play a campaign states is one premise: the build takes it as true, and no
Minecraft process has held it. The gate refuses a build that holds one, in the
place it refuses a build not proven completable, one reason per premise;
`--stage-anyway` overrides each on its own line and the token counts them. Every
direction is driven here: a premise refuses, no premise admits, the override
prints each, a record the gate cannot read refuses, and the seam a trial ledger
will answer through opens a premise it names and no other.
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
    return {"stated": len(rows), "tried": 0, "untried": len(rows), "plays": rows}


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
        "untried": 0,
        "plays_sha256": hashlib.sha256((tree / "validation" / "plays.json").read_bytes()).hexdigest(),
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


def test_the_seam_answers_untried_for_every_hash_and_opens_only_the_hash_a_trial_names(gate, tmp_path, monkeypatch):
    assert gate.premise_is_tried(HASH_A) is False
    assert gate.premise_is_tried(HASH_B) is False
    tree, _ = subject(
        tmp_path,
        gate,
        plays=record([row("play/the-blade-strikes", HASH_A), row("play/the-bell-rings", HASH_B)]),
    )
    reasons, proven = gate.premise_refusals(tree)
    assert len(reasons) == 2 and proven["tried"] == 0 and proven["untried"] == 2
    # A trial that names the first hash and no other: that premise opens, the other stands.
    monkeypatch.setattr(gate, "premise_is_tried", lambda h: h == HASH_A)
    reasons, proven = gate.premise_refusals(tree)
    assert len(reasons) == 1 and HASH_B in reasons[0] and HASH_A not in reasons[0]
    assert proven["tried"] == 1 and proven["untried"] == 1
    monkeypatch.setattr(gate, "premise_is_tried", lambda h: True)
    reasons, proven = gate.premise_refusals(tree)
    assert reasons == [] and proven["tried"] == 2 and proven["untried"] == 0
