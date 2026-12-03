r"""Guards for `tools/ci/check-gallery-performance.py` (spec-0150 §9).

The reds this gate exists to give: a gallery bot run that did not perform what
the path the build exported states — an input failed or not made, a verb or a
play failed, a play granted whole, a collapsed form or verb absent, no ride of
a kind, no act from a seat, a play read on no member of a party. The tests run
the gate over a small path and the report a green run writes of it, and
perturb each toward the shape it must refuse.
"""

from __future__ import annotations

import copy
import importlib.util
import json
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
CHECKER = REPO / "tools" / "ci" / "check-gallery-performance.py"

_spec = importlib.util.spec_from_file_location("check_gallery_performance", CHECKER)
gate = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(gate)

PATH = {
    "steps": [
        {"action": "select-class"},
        {"action": "perform", "of": {"verb": "reach", "id": "obj/a"}, "steps": [{"do": "go"}]},
        {
            "action": "perform",
            "of": {"verb": "ride", "id": "obj/b"},
            "steps": [{"do": "go"}, {"do": "mount", "aboard": "vehicle/gull", "vehicle_kind": "boat"}, {"do": "go", "aboard": "vehicle/gull"}],
        },
        {"action": "perform", "of": {"verb": "interact", "id": "obj/c"}, "steps": [{"do": "use-block", "aboard": "vehicle/gull"}]},
        {
            "action": "perform",
            "of": {"verb": "ride", "id": "obj/d"},
            "steps": [{"do": "mount", "aboard": "vehicle/cart", "vehicle_kind": "minecart"}, {"do": "dismount", "aboard": "vehicle/cart"}],
        },
        {"action": "perform", "of": {"verb": "ride", "id": "obj/e"}, "steps": [{"do": "mount", "aboard": "vehicle/horse", "vehicle_kind": "mount"}]},
        {
            "action": "perform",
            "of": {"play": "play/blade", "premise": "0" * 64, "for": {"objective": "obj/f"}},
            "steps": [{"do": "go"}, {"do": "strike-body"}],
        },
        {"action": "assert-complete"},
    ]
}

REPORT = {
    "inputs": {
        "steps": 10,
        "by_kind": {"go": 4, "mount": 3, "dismount": 1, "use-block": 1, "strike-body": 1},
        "performed": 8,
        "received": 1,
        "sent": 1,
        "granted": 0,
        "failed": 0,
        "not_made": 0,
    },
    "verbs": {"performed": 5, "failed": 0, "on_path": 5, "by_verb": {"reach": 1, "ride": 3, "interact": 1}},
    "plays": {
        "on_path": 1,
        "performed": 1,
        "failed": 0,
        "rows": [
            {
                "play": "play/blade",
                "premise": "0" * 64,
                "verdict": "performed",
                "steps": [{"do": "go", "ends": "performed"}, {"do": "strike-body", "ends": "sent"}],
                "outcome": {"held": True, "yields": []},
                "members": [
                    {"name": "party_idle", "holds": [{"term": "`dw.c_blade` for @s in 1..", "reads": False}], "yields": []}
                ],
            }
        ],
    },
}

LOG = (
    "perform binding (spec-0150 §9): 5 verb step(s) and 1 play step(s) written as inputs on 1 path(s); "
    "3 of 3 collapsed form(s) present (reach:walk 1, interact:block 1, ride:board 3); 11 input(s) (go 4); "
    "1 press(es) asked of the click question (DW1179)\n"
)


def run(path=PATH, report=REPORT, log=LOG, rides=True, party=True):
    return gate.check(path, report, log, rides, party)


def test_a_green_run_passes_with_every_count_printed():
    reds, out = run()
    assert reds == []
    text = "\n".join(out)
    assert "inputs: 10 stated by the report of 10 on the path's 6 perform step(s)" in text
    assert "verbs: 5 performed, 0 failed of 5 on the path (5 in the path)" in text
    assert "plays: 1 performed, 0 failed of 1 on the path (1 in the path), 1 row(s)" in text
    assert "collapsed forms: 3 of 3 present" in text
    assert "collapsed verbs performed on the path: 3 of 3" in text
    assert "rides: 3 mount(s) on 3 ride step(s) (boat, minecart, mount); 1 act(s) made from a seat (interact obj/c)" in text
    assert "members: 1 of 1 play row(s) read on 1 member reading(s)" in text
    # A member's reading that is false is printed, never judged.
    assert "play/blade on party_idle: `dw.c_blade` for @s in 1.. False" in text


def perturbed(edit):
    report = copy.deepcopy(REPORT)
    path = copy.deepcopy(PATH)
    log = edit(path, report)
    return run(path, report, log if isinstance(log, str) else LOG)[0]


def test_an_input_failed_or_not_made_is_red():
    reds = perturbed(lambda p, r: r["inputs"].update(failed=1))
    assert any("1 input(s) failed and 0 were not made" in x for x in reds)
    reds = perturbed(lambda p, r: r["inputs"].update(not_made=2))
    assert any("0 input(s) failed and 2 were not made" in x for x in reds)


def test_a_count_that_is_not_the_paths_is_red():
    reds = perturbed(lambda p, r: r["inputs"].update(steps=9))
    assert any("the report counts 9 input(s), the path states 10" in x for x in reds)
    reds = perturbed(lambda p, r: r["plays"].update(on_path=2, performed=2))
    assert any("the report counts 2 play(s) on the path, the path states 1" in x for x in reds)


def test_a_verb_failed_is_red():
    reds = perturbed(lambda p, r: r["verbs"].update(performed=4, failed=1))
    assert any("verbs: 4 performed and 1 failed of 5" in x for x in reds)


def test_a_play_failed_or_unperformed_is_red():
    def failed(p, r):
        r["plays"].update(performed=0, failed=1)
        row = r["plays"]["rows"][0]
        row["verdict"] = "failed"
        row["steps"][1]["ends"] = "failed"
        row["finding"] = {"class": "pick", "says": "the click meets minecraft:stone first"}

    reds = perturbed(failed)
    assert any("plays: 0 performed and 1 failed of 1" in x for x in reds)
    assert any("play/blade: failed (steps/1 strike-body failed) — the click meets minecraft:stone first" in x for x in reds)


def test_a_path_with_no_play_binds_nothing():
    def none(p, r):
        p["steps"] = [s for s in p["steps"] if "play" not in s.get("of", {})]
        r["inputs"]["steps"] = 8
        r["plays"].update(on_path=0, performed=0, rows=[])

    reds = perturbed(none)
    assert any("the path holds no play" in x for x in reds)


def test_a_whole_play_granted_is_red():
    reds = perturbed(lambda p, r: r["plays"].update(granted=1))
    assert any("a whole play was granted: granted" in x for x in reds)
    reds = perturbed(lambda p, r: r["plays"]["rows"][0].update(grant={"function": "x"}))
    assert any("a whole play was granted: play/blade.grant" in x for x in reds)


def test_a_row_that_does_not_list_the_paths_inputs_is_red():
    reds = perturbed(lambda p, r: r["plays"]["rows"][0]["steps"].pop())
    assert any("play/blade: its row lists ['go'], the path states ['go', 'strike-body']" in x for x in reds)


def test_a_form_absent_from_the_build_is_red():
    reds = perturbed(lambda p, r: LOG.replace("3 of 3 collapsed form(s) present (reach:walk 1, interact:block 1, ride:board 3)", "2 of 3 collapsed form(s) present (reach:walk 1, interact:block 0, ride:board 3)"))
    assert any("collapsed forms: 2 of 3 present; absent: interact:block" in x for x in reds)
    reds = perturbed(lambda p, r: "no line\n")
    assert any("0 `perform binding:` line(s)" in x for x in reds)


def test_a_collapsed_verb_the_run_did_not_perform_is_red():
    reds = perturbed(lambda p, r: r["verbs"]["by_verb"].pop("interact"))
    assert any("collapsed verb(s) the run performed none of: interact" in x for x in reds)


def test_rides_of_every_kind_and_an_act_from_a_seat():
    def no_horse(p, r):
        p["steps"][5]["steps"][0]["vehicle_kind"] = "boat"

    reds = perturbed(no_horse)
    assert any("mounts ['boat', 'minecart'], not one of each kind" in x for x in reds)

    def no_seat(p, r):
        p["steps"][3]["steps"][0].pop("aboard")

    reds = perturbed(no_seat)
    assert any("no ride stays aboard" in x for x in reds)


def test_a_play_read_on_no_member_is_red_only_on_a_party_run():
    report = copy.deepcopy(REPORT)
    report["plays"]["rows"][0].pop("members")
    reds, _ = run(report=report, party=True)
    assert reds == ["play(s) read on no member present: play/blade"]
    reds, _ = run(report=report, party=False)
    assert reds == []


def test_the_command_line_prints_and_exits(tmp_path: Path):
    (tmp_path / "path.json").write_text(json.dumps(PATH))
    (tmp_path / "report.json").write_text(json.dumps(REPORT))
    (tmp_path / "build.log").write_text(LOG)
    base = [sys.executable, str(CHECKER), "--path", str(tmp_path / "path.json"), "--report", str(tmp_path / "report.json")]
    ok = subprocess.run(base + ["--build-log", str(tmp_path / "build.log"), "--rides", "--party"], capture_output=True, text=True)
    assert ok.returncode == 0, ok.stdout + ok.stderr
    assert "plays: 1 performed" in ok.stdout
    bad = copy.deepcopy(REPORT)
    bad["plays"]["failed"] = 1
    (tmp_path / "report.json").write_text(json.dumps(bad))
    red = subprocess.run(base, capture_output=True, text=True)
    assert red.returncode == 1
    assert "::error::plays: 1 performed and 1 failed of 1" in red.stdout


def test_what_the_path_cannot_hold_is_named_unbound_and_never_passed():
    log = LOG.replace("3 of 3 collapsed form(s) present (reach:walk 1, interact:block 1, ride:board 3)", "4 of 4 collapsed form(s) present (reach:walk 1, interact:block 1, ride:board 3, expire:walk 2)")
    reds, out = run(log=log)
    assert reds == []
    text = "\n".join(out)
    assert "UNBOUND (a recorded debt): collapsed verb(s) on no step of the path this job walks: expire" in text
    assert "collapsed verbs performed on the path: 3 of 4" in text
    # No granted step on the path: both granted cases named.
    assert "UNBOUND (a recorded debt): input case(s) no step of the path this job walks makes: granted go, granted act" in text
    assert "input cases on the path: 8 of 10" in text
