"""The staging gate (`tools/creator/staging-gate.py`).

A gate nobody has falsified is decoration, and this one is specifically the kind
that could be: it is easy to write a coverage checker that only ever says yes.
So every verdict it can reach is driven here over synthetic campaigns and build
trees, in BOTH directions — the red is produced, then the exact condition is
undone and the same row goes green.

The direction that actually drifts on this project is the FIRST test below: a
new owner finding lands in the ledger with no general form yet. That is the
event this gate exists for, and it must red immediately and without argument.

The live ledger against the real island build is checked by the CI step itself;
these fixtures keep the detector failing for the right reasons as that ledger
grows.
"""

import importlib.util
import json
import pathlib
import sys

import pytest

SCRIPT = pathlib.Path(__file__).resolve().parents[1] / "creator" / "staging-gate.py"
REPO_ROOT = pathlib.Path(__file__).resolve().parents[2]


@pytest.fixture(scope="module")
def gate():
    spec = importlib.util.spec_from_file_location("staging_gate", SCRIPT)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


_ENGINES: dict[int, object] = {}


def engine_of(gate):
    """The one `Engine` this module judges against, built once.

    `Engine()` reads the live tree — every DW declaration, test and catalogue row
    under `crates/` and `docs/` — which costs seconds and is the instrument, not
    the subject: no test here writes to the repository, so every construction
    would read the same facts. The campaign and build each test perturbs are the
    `Subject`, and those are built fresh per test.
    """
    if id(gate) not in _ENGINES:
        _ENGINES[id(gate)] = gate.Engine()
    return _ENGINES[id(gate)]


_LIVE_CODES: list[str] = []


def live_codes() -> list[str]:
    """Every DW code this repository's source declares — what an engine built
    from this tree carries, and so what a fixture build made by "this engine"
    states in its manifest. Read through the one source reader
    (`tools/ci/check-dw-codes.py`), once."""
    if not _LIVE_CODES:
        path = REPO_ROOT / "tools" / "ci" / "check-dw-codes.py"
        spec = importlib.util.spec_from_file_location("dw_codes_fixture", path)
        mod = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(mod)
        _LIVE_CODES.extend(sorted(mod.source_codes()))
    return _LIVE_CODES


def manifest(*, codes=None, version="0.0.0-fixture", **fields) -> str:
    """A build's `manifest.json` as the engine writes it: `delvec_version` and
    `dw_codes` (the codes the building engine carries — by default every code
    this tree declares), plus whatever the test names."""
    doc = {"delvec_version": version, "dw_codes": live_codes() if codes is None else codes}
    doc.update(fields)
    return json.dumps(doc)


# A DW code that certainly exists, is documented and is asserted by a test.
# DW0100 is the stage-schema conformance error — the oldest rule in the
# compiler; if it ever stops existing the whole DSL has been replaced.
LIVE_CODE = "DW0100"


# The staging gate RECORDS a campaign's declared `dsl_version` in its report and
# compares it to nothing (`stage_versions` in tools/creator/staging-gate.py). Every
# fixture here therefore names a number chosen for the test rather than the
# engine's, which is what the other literals in this file already do — a
# `dsl_version` bump edits the engine and never this file.
FIXTURE_DSL_VERSION = "0.10.0"


def make_campaign(tmp_path, *, objectives, dsl_version="0.10.0"):
    """A minimal campaign source tree: one stage file with the given nodes."""
    d = tmp_path / "camp"
    d.mkdir(exist_ok=True)
    (d / "quests.json").write_text(
        json.dumps(
            {
                "dsl_version": dsl_version,
                "stage": 5,
                "content": {"quests": [{"id": "quest/a", "objectives": objectives}]},
            }
        )
    )
    return d


def make_build(tmp_path, *, validation=None, with_manifest=True):
    b = tmp_path / "out"
    (b / "validation").mkdir(parents=True, exist_ok=True)
    if with_manifest:
        (b / "manifest.json").write_text(manifest())
    for name, doc in (validation or {}).items():
        (b / "validation" / name).write_text(json.dumps(doc))
    return b


def run(gate, tmp_path, row, *, objectives=None, dsl_version="0.10.0", validation=None):
    camp = make_campaign(
        tmp_path,
        objectives=objectives if objectives is not None else [{"type": "interact"}],
        dsl_version=dsl_version,
    )
    build = make_build(tmp_path, validation=validation)
    subj = gate.Subject(camp, build)
    return gate.adjudicate(row, engine_of(gate), subj)


BOUND_ROW = {
    "id": "t",
    "finding": "f",
    "carrier": {"kind": "dw", "code": LIVE_CODE},
    "binding": {
        "kind": "dsl",
        "files": ["quests.json"],
        "match": {"eq": {"type": "interact"}},
    },
}


def test_a_bound_row_is_the_baseline(gate, tmp_path):
    """Everything below is a departure from this, so it has to hold first."""
    r = run(gate, tmp_path, BOUND_ROW)
    assert r["verdict"] == "BOUND"
    assert r["binding"] == 1


# ---------------------------------------------------------------------------
# The direction that actually drifts
# ---------------------------------------------------------------------------


def test_a_new_finding_with_no_general_form_is_red(gate, tmp_path):
    """The event this gate exists for: a playtest produces a finding, the
    instance gets fixed, and nobody builds the class. Red, immediately."""
    row = {"id": "new", "finding": "the owner hit something new", "carrier": None}
    assert run(gate, tmp_path, row)["verdict"] == "NO-GENERAL-FORM"


def test_and_it_goes_green_when_the_general_form_is_built(gate, tmp_path):
    """The same row, once someone writes the check and a binding probe."""
    assert run(gate, tmp_path, dict(BOUND_ROW, id="new"))["verdict"] == "BOUND"


def test_a_bare_disposition_label_does_not_buy_an_exemption(gate, tmp_path):
    """rule 2's escape is a JUSTIFIED reason, not a keyword. A row that types
    the magic word and says nothing is still a red."""
    row = {
        "id": "lazy",
        "finding": "f",
        "carrier": None,
        "disposition": "no-machine-form",
        "justification": "too hard",
    }
    r = run(gate, tmp_path, row)
    assert r["verdict"] == "NO-GENERAL-FORM"
    assert "not a reason" in r["detail"]


def test_a_substantive_justification_is_the_one_permitted_exemption(gate, tmp_path):
    row = {
        "id": "prose",
        "finding": "f",
        "carrier": None,
        "disposition": "no-machine-form",
        "justification": (
            "Translation register is an aesthetic judgement; the measured "
            "detector for it ran at chance and was kept out of every gate."
        ),
    }
    assert run(gate, tmp_path, row)["verdict"] == "DECLARED-UNCOVERABLE"


# ---------------------------------------------------------------------------
# The direction that drifts slowly: a check rots
# ---------------------------------------------------------------------------


def test_a_carrier_the_engine_does_not_have_is_red(gate, tmp_path):
    row = dict(BOUND_ROW, id="gone", carrier={"kind": "dw", "code": "DW9998"})
    r = run(gate, tmp_path, row)
    assert r["verdict"] == "MISSING-CHECK"
    assert "DW9998" in r["detail"]


def built_by(gate, tmp_path, *, codes, version="1.12.0"):
    """`run`'s campaign over a build whose manifest says an engine carrying
    exactly `codes` built it."""
    camp = make_campaign(tmp_path, objectives=[{"type": "interact"}])
    build = make_build(tmp_path)
    (build / "manifest.json").write_text(manifest(codes=codes, version=version))
    return gate.Subject(camp, build)


def test_a_carrier_the_source_has_and_the_building_engine_lacks_is_refused(gate, tmp_path):
    """The carrier is judged against the engine that BUILT the tree, never
    against the source this gate reads. LIVE_CODE is live in source,
    documented and tested; the build was compiled by an engine whose registry
    did not hold it — a tree that engine built was never judged by the rule, so
    the row it carries is not covered here. Refused by name, saying which
    engine built the tree and that it predates the code."""
    others = [c for c in live_codes() if c != LIVE_CODE]
    subj = built_by(gate, tmp_path, codes=others)
    r = gate.adjudicate(dict(BOUND_ROW, id="str"), engine_of(gate), subj)
    assert r["verdict"] == "MISSING-CHECK", r
    assert r["verdict"] in gate.RED_VERDICTS
    assert LIVE_CODE in r["detail"]
    assert "delvec 1.12.0" in r["detail"]
    assert "predates" in r["detail"]
    assert f"lists {len(others)} code(s)" in r["detail"]


def test_the_same_carrier_the_building_engine_has_is_bound(gate, tmp_path):
    """ONE variable against the test above: the building engine's registry
    holds the code. Same source, same campaign, same row — BOUND."""
    subj = built_by(gate, tmp_path, codes=[LIVE_CODE])
    r = gate.adjudicate(dict(BOUND_ROW, id="str"), engine_of(gate), subj)
    assert (r["verdict"], r["binding"]) == ("BOUND", 1), r


def test_a_carrier_list_is_refused_when_the_building_engine_lacks_one_member(gate, tmp_path):
    """`str-01`'s shape: a list carrier one of whose codes landed after the
    tree was built. The member the engine has does not carry the row."""
    row = dict(BOUND_ROW, id="str", carrier={"kind": "dw", "code": [LIVE_CODE, "DW0378"]})
    subj = built_by(gate, tmp_path, codes=[LIVE_CODE])
    r = gate.adjudicate(row, engine_of(gate), subj)
    assert r["verdict"] == "MISSING-CHECK", r
    assert "DW0378" in r["detail"] and "predates" in r["detail"]


def test_a_build_whose_manifest_names_no_carried_codes_is_refused(gate, tmp_path):
    """A tree from an engine that did not record its codes cannot answer, and
    "cannot answer" is never "carried": refused, naming the engine and the
    missing record."""
    camp = make_campaign(tmp_path, objectives=[{"type": "interact"}])
    build = make_build(tmp_path)
    (build / "manifest.json").write_text(json.dumps({"delvec_version": "1.12.0", "outputs": {}}))
    r = gate.adjudicate(dict(BOUND_ROW, id="str"), engine_of(gate), gate.Subject(camp, build))
    assert r["verdict"] == "MISSING-CHECK", r
    assert "dw_codes" in r["detail"] and "delvec 1.12.0" in r["detail"]
    build_none = make_build(tmp_path / "bare", with_manifest=False)
    r = gate.adjudicate(dict(BOUND_ROW, id="str"), engine_of(gate), gate.Subject(camp, build_none))
    assert r["verdict"] == "MISSING-CHECK", r
    assert "no manifest.json" in r["detail"]


def test_the_cli_refuses_a_build_its_engine_predates(gate, tmp_path):
    """End to end through the real gate: the refusal reaches the operator by
    name, and no token is minted."""
    camp = make_campaign(tmp_path, objectives=[{"type": "interact"}])
    tree = make_build(tmp_path)
    others = [c for c in live_codes() if c != LIVE_CODE]
    (tree / "manifest.json").write_text(manifest(codes=others, version="1.12.0", outputs={"a": "b"}))
    proc = stage(camp, tree, green_ledger(tmp_path))
    assert proc.returncode == 1, proc.stderr
    assert "not carried by the engine that built this tree (delvec 1.12.0)" in proc.stderr
    assert not (tree / "staging-admission.json").exists()


def test_a_named_invariant_that_no_longer_exists_is_red(gate, tmp_path):
    row = dict(
        BOUND_ROW,
        id="inv",
        carrier={"kind": "invariant", "test": "a_test_nobody_ever_wrote"},
    )
    assert run(gate, tmp_path, row)["verdict"] == "MISSING-CHECK"


def test_a_real_invariant_restores_it(gate, tmp_path):
    """`assert_distress_never_stacks` is the generator-side proof that scatter
    is embedded rather than stacked — the island's round-13 debris finding."""
    row = dict(
        BOUND_ROW,
        id="inv",
        carrier={"kind": "invariant", "test": "assert_distress_never_stacks"},
    )
    assert run(gate, tmp_path, row)["verdict"] == "BOUND"


def test_an_artifact_this_build_never_emitted_is_red(gate, tmp_path):
    row = dict(
        BOUND_ROW,
        id="art",
        carrier={"kind": "artifact", "file": "lethal-gate.json"},
        binding={"kind": "artifact", "file": "lethal-gate.json", "path": "cells"},
    )
    assert run(gate, tmp_path, row)["verdict"] == "MISSING-CHECK"


def test_the_same_artifact_binds_once_the_build_emits_it(gate, tmp_path):
    row = dict(
        BOUND_ROW,
        id="art",
        carrier={"kind": "artifact", "file": "lethal-gate.json"},
        binding={"kind": "artifact", "file": "lethal-gate.json", "path": "cells"},
    )
    r = run(gate, tmp_path, row, validation={"lethal-gate.json": {"cells": 42}})
    assert r["verdict"] == "BOUND"
    assert r["binding"] == 42


# ---------------------------------------------------------------------------
# Vacuity: the three ways this project's greens have lied
# ---------------------------------------------------------------------------


def test_a_check_that_matches_nothing_is_named_by_which_zero_it_is(gate, tmp_path):
    """The island's floor gate examined zero enemies for nineteen rounds and
    was green every time.

    This row selects its class by identity, so the zero is MEASURED, and a
    measured zero of the class across the declared design is `INAPPLICABLE`:
    counted, never silent, and not a refusal — the surface is optional and
    this campaign does not use it. Which zero a zero is, is the two tests
    below; that it is never an unremarked zero is this one."""
    r = run(gate, tmp_path, BOUND_ROW, objectives=[{"type": "narrate"}])
    assert r["verdict"] == "INAPPLICABLE"
    assert r["verdict"] not in gate.RED_VERDICTS
    assert r["verdict"] in gate.NOT_A_GAP_VERDICTS
    assert r["binding"] == 0


def test_an_unbound_row_names_which_kind_of_zero_it_is(gate, tmp_path):
    """Objects that COULD carry the defect exist; the declaration the check
    keys off does not. That is the floor-gate shape, and it stays red."""
    row = dict(
        BOUND_ROW,
        id="z",
        applies_when={
            "kind": "dsl",
            "files": ["quests.json"],
            "match": {"eq": {"type": "narrate"}},
        },
    )
    r = run(gate, tmp_path, row, objectives=[{"type": "narrate"}])
    assert r["verdict"] == "UNBOUND"
    assert r["precondition"] == 1


def test_a_zero_precondition_is_labelled_inapplicable_and_does_not_refuse(gate, tmp_path):
    """A campaign declaring none of the objects the class needs cannot exercise
    it. That is a fact for the round summary — and it is not a refusal: the
    class it is about is an OPTIONAL surface this campaign did not use, and a
    surface the DSL requires cannot be absent from a build that compiled."""
    row = dict(
        BOUND_ROW,
        id="z",
        applies_when={
            "kind": "dsl",
            "files": ["quests.json"],
            "match": {"eq": {"type": "volley"}},
        },
    )
    r = run(gate, tmp_path, row, objectives=[{"type": "narrate"}])
    assert r["verdict"] == "INAPPLICABLE"
    assert r["precondition"] == 0
    assert r["verdict"] not in gate.RED_VERDICTS


# ---------------------------------------------------------------------------
# The blockout: a pre-detail site-plan subject (spec-0049) is not stageable
#
# A campaign is staged only once detailed: the first time a player meets it is
# its finished first version. `main` refuses a pre-detail blockout before any
# row is adjudicated, with or without `--strict`, and `--stage-anyway` does not
# reach it. Adjudication itself knows no stage — the helpers below also serve
# as a site-plan subject for the row-level tests, whose verdicts are the same
# on any subject.
# ---------------------------------------------------------------------------


def make_blockout_campaign(tmp_path, *, objectives=None, detail_plan=False):
    d = make_campaign(
        tmp_path,
        objectives=objectives if objectives is not None else [{"type": "talk-to"}],
        dsl_version="0.14.0",
    )
    (d / "site-plan.json").write_text(
        json.dumps({"dsl_version": "0.14.0", "stage": "site-plan", "content": {"boxes": []}})
    )
    if detail_plan:
        (d / "detail-plan.json").write_text(
            json.dumps({"dsl_version": "0.15.0", "stage": "detail-plan", "content": {}})
        )
    return d


def make_blockout_build(
    tmp_path, *, validation=None, inputs=("quests.json", "site-plan.json"), massed=("node/hall",),
    line_count=None,
):
    b = make_build(tmp_path, validation=validation)
    (b / "manifest.json").write_text(
        manifest(inputs={k: "0" * 8 for k in inputs}, outputs={})
    )
    if massed is not None:
        n = len(massed) if line_count is None else line_count
        (b / "validation").mkdir(parents=True, exist_ok=True)
        (b / "validation" / "blockout.json").write_text(
            json.dumps(
                {
                    "line": f"blockout binding: 2 place(s) massed ({2 - n} detailed, so {n} massed "
                    "by the derivation; 0 roof zone(s) massed), 0 fixed ring ground cell(s) laid.",
                    "boxes": 2,
                    "detailed": 2 - n,
                    "massed": list(massed),
                }
            )
        )
    return b


# An identity-shaped probe over a class the subject declares zero of.
IDENTITY_ZERO_ROW = {
    "id": "z",
    "finding": "f",
    "carrier": {"kind": "dw", "code": LIVE_CODE},
    "binding": {
        "kind": "dsl",
        "files": ["quests.json"],
        "match": {"eq": {"type": "volley"}},
    },
}


def adjudicate_on(gate, camp, build, row):
    return gate.adjudicate(row, engine_of(gate), gate.Subject(camp, build))


def test_the_same_zero_on_an_assembled_campaign_is_counted_inapplicable(gate, tmp_path):
    """A measured double zero is `INAPPLICABLE` — and never `UNBOUND`, whose
    whole content is that nobody looked. It is counted, not refused, and
    `--strict` does not add it."""
    r = run(gate, tmp_path, IDENTITY_ZERO_ROW, objectives=[{"type": "talk-to"}])
    assert r["verdict"] not in gate.RED_VERDICTS
    assert r["verdict"] == "INAPPLICABLE"
    assert (r["binding"], r["precondition"]) == (0, 0)
    assert "never measured" not in r["detail"]


def test_an_identity_zero_on_an_assembled_campaign_is_measured_not_guessed(gate, tmp_path):
    """The defect this branch closes, driven both ways.

    A deliberately small campaign contains none of a past finding's objects.
    The row's probe COUNTED that — an identity predicate over the declared
    design has nothing standing behind it for a precondition probe to find —
    so reporting `UNBOUND`, whose detail says *which kind of zero this is was
    never measured*, was the gate stating its own ignorance where it held the
    number. Declaring one object of the class turns the same row green, which
    is what makes the zero a fact about the campaign."""
    absent = run(gate, tmp_path, IDENTITY_ZERO_ROW, objectives=[{"type": "talk-to"}])
    assert absent["verdict"] == "INAPPLICABLE"
    assert absent["verdict"] not in gate.RED_VERDICTS
    assert (absent["binding"], absent["precondition"]) == (0, 0)
    assert "selects the object class by identity" in absent["detail"]

    present = run(gate, tmp_path, IDENTITY_ZERO_ROW, objectives=[{"type": "volley"}])
    assert present["verdict"] == "BOUND"
    assert present["binding"] == 1


def test_a_declaration_shaped_zero_on_an_assembled_campaign_still_says_nobody_looked(
    gate, tmp_path
):
    """The bound, on the subject where it matters most. A `has` predicate can
    be narrower than its carriers, so its zero is the island's floor gate and
    the gate must keep demanding a probe — on an assembled campaign exactly as
    on a blockout. Perturbed the only way this branch could answer wrongly:
    the same binding, the same campaign, one declared `applies_when`, and the
    zero becomes classifiable."""
    row = dict(
        IDENTITY_ZERO_ROW,
        id="decl-assembled",
        binding={"kind": "dsl", "files": ["quests.json"], "match": {"has": ["container"]}},
    )
    r = run(gate, tmp_path, row, objectives=[{"type": "collect"}])
    assert r["verdict"] == "UNBOUND"
    assert "never measured" in r["detail"]

    carriers_exist = dict(
        row,
        applies_when={
            "kind": "dsl", "files": ["quests.json"], "match": {"eq": {"type": "collect"}},
        },
    )
    r = run(gate, tmp_path, carriers_exist, objectives=[{"type": "collect"}])
    assert r["verdict"] == "UNBOUND"
    assert r["precondition"] == 1
    assert "never measured" not in r["detail"]

    class_absent = dict(
        row,
        applies_when={
            "kind": "dsl", "files": ["quests.json"], "match": {"eq": {"type": "volley"}},
        },
    )
    r = run(gate, tmp_path, class_absent, objectives=[{"type": "collect"}])
    assert r["verdict"] == "INAPPLICABLE"
    assert r["precondition"] == 0


def test_a_nonzero_precondition_stays_red_on_a_blockout(gate, tmp_path):
    """The quietly-lost direction: objects that could carry the defect exist
    (the precondition measures non-zero), and the check is inert over them.
    A blockout buys no forgiveness for that."""
    row = dict(
        IDENTITY_ZERO_ROW,
        id="lost",
        applies_when={
            "kind": "dsl",
            "files": ["quests.json"],
            "match": {"eq": {"type": "talk-to"}},
        },
    )
    camp = make_blockout_campaign(tmp_path)
    build = make_blockout_build(tmp_path)
    r = adjudicate_on(gate, camp, build, row)
    assert r["verdict"] == "UNBOUND"
    assert r["precondition"] == 1


def test_a_declaration_shaped_zero_without_a_probe_stays_red_on_a_blockout(gate, tmp_path):
    """A `has` predicate can be narrower than its carriers (the island's floor
    gate counted `tier`, not actors), so its zero is ambiguous and the stage
    cannot answer it. The gate keeps refusing to guess, blockout or not."""
    row = dict(
        IDENTITY_ZERO_ROW,
        id="decl",
        binding={
            "kind": "dsl",
            "files": ["quests.json"],
            "match": {"has": ["container"]},
        },
    )
    camp = make_blockout_campaign(tmp_path)
    build = make_blockout_build(tmp_path)
    r = adjudicate_on(gate, camp, build, row)
    assert r["verdict"] == "UNBOUND"
    assert "never measured" in r["detail"]


# ---------------------------------------------------------------------------
# A campaign-source FILE class is self-measuring too
#
# The storybook is `campaigns/<id>/README.md` — a file, not a declaration. No
# stage document says a campaign has one, so the only probe that could answer
# "does this campaign publish release notes" is the binding itself, which
# `load_ledger` refuses outright. The property `probe_is_self_measuring` tests
# is about WHAT A PROBE COUNTS, and it was keyed to `kind == "dsl"`; a
# `campaign` glob with no `contains` counts the object class itself.
#
# That clause is a LOOSENING, so every test below drives one edge of its bound.
# ---------------------------------------------------------------------------


STORYBOOK_ROW = {
    "id": "book",
    "finding": "f",
    "carrier": {"kind": "tool", "script": "creator/check-storybook-version.py"},
    "binding": {"kind": "campaign", "glob": "README*.md"},
}


def test_the_same_missing_storybook_on_an_assembled_campaign_is_inapplicable(gate, tmp_path):
    """The file class is self-measuring on every subject, so the verdict is the
    measured `INAPPLICABLE`."""
    camp = make_campaign(tmp_path, objectives=[{"type": "talk-to"}])
    build = make_build(tmp_path)
    r = adjudicate_on(gate, camp, build, STORYBOOK_ROW)
    assert r["verdict"] == "INAPPLICABLE"


def test_a_contains_glob_with_candidates_present_stays_red_on_a_blockout(gate, tmp_path):
    """The opposite shape, and the one that must NOT be widened: a `contains`
    glob counts a declaration INSIDE carriers that exist. Two storybooks, no
    marker in either, is the floor gate's zero wearing a file's clothes."""
    camp = make_blockout_campaign(tmp_path)
    (camp / "README.md").write_text("# a delve\n")
    (camp / "README.zh-CN.md").write_text("# a delve\n")
    row = dict(
        STORYBOOK_ROW,
        id="marker",
        binding={
            "kind": "campaign",
            "glob": "README*.md",
            "contains": "Requires delve engine",
        },
    )
    r = adjudicate_on(gate, camp, make_blockout_build(tmp_path), row)
    assert r["verdict"] == "UNBOUND"
    assert "of 2 candidates" in r["detail"]


def test_a_directory_standing_where_the_file_belongs_fails_closed(gate, tmp_path):
    """`is_file()` answers an honest False for a directory, so the count would
    be a wrong measurement rather than a measured zero. Any non-file match
    withdraws the self-measuring claim."""
    camp = make_blockout_campaign(tmp_path)
    (camp / "README.md").mkdir()
    r = adjudicate_on(gate, camp, make_blockout_build(tmp_path), STORYBOOK_ROW)
    assert r["verdict"] == "UNBOUND"


def test_a_storybook_that_is_there_binds(gate, tmp_path):
    camp = make_blockout_campaign(tmp_path)
    (camp / "README.md").write_text("# a delve\n")
    r = adjudicate_on(gate, camp, make_blockout_build(tmp_path), STORYBOOK_ROW)
    assert r["verdict"] == "BOUND"
    assert r["binding"] == 1


def test_an_out_glob_zero_is_not_self_measuring_on_a_blockout(gate, tmp_path):
    """The clause is about the campaign SOURCE. An `out` glob counts derived
    output one step from a declaration, and stays ambiguous — which is why
    tm-03 needed a real precondition rather than this."""
    row = dict(
        STORYBOOK_ROW,
        id="derived",
        binding={
            "kind": "out",
            "glob": "packtest-datapack/**/declared_difficulty.mcfunction",
        },
    )
    camp = make_blockout_campaign(tmp_path)
    r = adjudicate_on(gate, camp, make_blockout_build(tmp_path), row)
    assert r["verdict"] == "UNBOUND"
    assert "never measured" in r["detail"]


def test_an_unemitted_artifact_with_declared_objects_is_missing_check(gate, tmp_path):
    """combat-plan.json absent while the campaign stages fights: the build
    lost its ledger. Red on every subject, blockout included."""
    row = dict(
        IDENTITY_ZERO_ROW,
        id="art",
        carrier={"kind": "dw", "code": LIVE_CODE},
        binding={"kind": "artifact", "file": "combat-plan.json", "path": "fights.total"},
        applies_when={
            "kind": "dsl",
            "files": ["quests.json"],
            "match": {"eq": {"type": "talk-to"}},
        },
    )
    camp = make_blockout_campaign(tmp_path)
    build = make_blockout_build(tmp_path)
    r = adjudicate_on(gate, camp, build, row)
    assert r["verdict"] == "MISSING-CHECK"
    assert "emitted no ledger" in r["detail"]


def test_an_unemitted_artifact_whose_class_measures_zero_is_explained(gate, tmp_path):
    """The compiler emits these ledgers only over objects that exist, so a
    measured-zero precondition explains the absence: INAPPLICABLE."""
    row = dict(
        IDENTITY_ZERO_ROW,
        id="art0",
        binding={"kind": "artifact", "file": "combat-plan.json", "path": "fights.total"},
        applies_when={
            "kind": "dsl",
            "files": ["quests.json"],
            "match": {"eq": {"type": "volley"}},
        },
    )
    r = run(gate, tmp_path, row, objectives=[{"type": "talk-to"}])
    assert r["verdict"] == "INAPPLICABLE"


def test_an_unemitted_artifact_without_a_probe_is_still_missing_check(gate, tmp_path):
    row = dict(
        IDENTITY_ZERO_ROW,
        id="artn",
        binding={"kind": "artifact", "file": "combat-plan.json", "path": "fights.total"},
    )
    camp = make_blockout_campaign(tmp_path)
    build = make_blockout_build(tmp_path)
    assert adjudicate_on(gate, camp, build, row)["verdict"] == "MISSING-CHECK"


def test_a_blockout_buys_nothing_for_the_other_reds(gate, tmp_path):
    """NO-GENERAL-FORM is about the ledger and the engine, not about this
    build's content; the stage cannot touch it."""
    camp = make_blockout_campaign(tmp_path)
    build = make_blockout_build(tmp_path)
    ngf = {"id": "ngf", "finding": "f", "carrier": None}
    assert adjudicate_on(gate, camp, build, ngf)["verdict"] == "NO-GENERAL-FORM"


def test_a_row_may_not_declare_its_own_binding_as_its_precondition(gate, tmp_path):
    """The self-grant guard: an exemption a row can grant itself is not a
    gate."""
    bad = tmp_path / "l.json"
    probe = {
        "kind": "dsl",
        "files": ["quests.json"],
        "match": {"eq": {"type": "volley"}},
    }
    bad.write_text(
        json.dumps(
            {
                "findings": [
                    {
                        "id": "x",
                        "finding": "f",
                        "carrier": {"kind": "dw", "code": LIVE_CODE},
                        "binding": probe,
                        "applies_when": probe,
                    }
                ]
            }
        )
    )
    with pytest.raises(ValueError, match="grant itself"):
        gate.load_ledger(bad)


def proofs(tree, *, critical_path=True, world=True, other_build=False, items=0, objects=True, plays=True):
    """The two machine-proof records the gate demands before it mints a token,
    written BESIDE `tree` for its current `manifest.json`: a bot ladder run
    report whose critical path passed, and a written-world record that passed.
    Each keyword perturbs one of them toward what the gate must refuse.

    A build whose manifest lists the code set of spec-0147 also owes its
    `validation/plays.json`; one that states no play gets the record that says
    so (`plays=False` leaves it absent, for the test that refuses its absence)."""
    import hashlib as _h

    tree = pathlib.Path(tree)
    m = tree / "manifest.json"
    record = tree / "validation" / "plays.json"
    if plays and m.is_file() and not record.exists():
        listed = set(json.loads(m.read_text()).get("dw_codes") or [])
        if {"DW1159", "DW1160", "DW1161", "DW1162", "DW1163"} <= listed:
            record.parent.mkdir(parents=True, exist_ok=True)
            record.write_text(json.dumps({"stated": 0, "plays": []}))
    sha = _h.sha256(m.read_bytes()).hexdigest() if m.is_file() else None
    if other_build and sha:
        sha = "0" * 64
    where = tree.parent / f"{tree.name}.proofs"
    where.mkdir(parents=True, exist_ok=True)
    run = where / "run-report.json"
    run.write_text(json.dumps({
        "version": 1, "campaign_id": "c", "difficulty": "normal", "harness_crash": None,
        "stages": [{"stage": "critical-path", "ran": True, "passed": critical_path,
                    "findings": [], "failures": [] if critical_path else ["step 4: No path to the goal!"]}],
        "build": {"manifest": str(m), "manifest_sha256": sha},
    }))
    ww = where / "written-world.json"
    ww.write_text(json.dumps({
        "check": "written-world", "code": "DW0955",
        "verdict": "pass" if world and not items and objects else "fail",
        "cells_verdict": "pass" if world else "fail",
        "manifest_sha256": sha, "compared": 100,
        "classes": {"gravity": 0, "fluid": 0, "re-derived": 0, "clock": 0, "model": 0 if world else 7},
        "model_sample": [] if world else [{"cell": [30, 86, 48], "written": "minecraft:oak_planks",
                                            "server": "minecraft:structure_void"}],
        # An item entity on the ground moves no cell: the record reds on the
        # count alone (`check-written-world.py`'s item-entity arm).
        "item_entities": {"entities": items, "items": items, "declared": 0,
                          "sample": [{"pos": [118.84, 66.0, 99.7], "item": "minecraft:gravel", "count": 1}] if items else []},
        **({} if objects is None else {"objects": {
            "verdict": "pass" if objects else "fail", "differing": 0 if objects else 1,
            "sample": [] if objects else ["entity minecraft:villager at [5, 65, 4]: Tags differ"],
        }}),
    }))
    return ["--run-report", str(run), "--written-world", str(ww)]


def stage(camp, tree, ledger, *extra):
    return subprocess.run(
        [sys.executable, str(SCRIPT), "--campaign", str(camp), "--build", str(tree), *proofs(tree),
         "--ledger", str(ledger), *extra],
        capture_output=True, text=True,
    )


def green_ledger(tmp_path):
    ledger = tmp_path / "led.json"
    ledger.write_text(json.dumps({"findings": [dict(BOUND_ROW, id="ok")]}))
    return ledger


def test_a_blockout_is_refused_with_and_without_strict(gate, tmp_path):
    """The floor did not drop: a blockout whose every row would pass is still
    refused, on the default path and under `--strict`, with the reason and the
    remedy, and no token is minted."""
    camp = make_blockout_campaign(tmp_path, objectives=[{"type": "interact"}])
    tree = make_blockout_build(tmp_path)
    ledger = green_ledger(tmp_path)
    for extra in ((), ("--strict",)):
        proc = stage(camp, tree, ledger, *extra)
        assert proc.returncode == 1, (extra, proc.stderr)
        assert "not stageable" in proc.stderr
        assert "staged only once detailed" in proc.stderr
        assert "delvec detail" in proc.stderr
        assert not (tree / "staging-admission.json").exists()


def test_the_same_campaign_detailed_is_stageable(gate, tmp_path):
    """One variable moves — the detail-plan document, in the source and in the
    compiler's record, with every place filled — and the same ledger admits it."""
    camp = make_blockout_campaign(tmp_path, objectives=[{"type": "interact"}], detail_plan=True)
    tree = make_blockout_build(
        tmp_path, inputs=("quests.json", "site-plan.json", "detail-plan.json"), massed=()
    )
    proc = stage(camp, tree, green_ledger(tmp_path))
    assert proc.returncode == 0, proc.stderr
    assert (tree / "staging-admission.json").is_file()


def test_a_stand_in_never_ships(gate, tmp_path):
    """spec-0098 criterion 18. A detailed campaign whose build's derivation still
    masses one place is refused, naming it; the same build with that place bound
    is admitted; and the count is read from the binding LINE, so a record that
    names nobody while its line counts one place is refused too."""
    def build(name, **kw):
        root = tmp_path / name
        root.mkdir()
        camp = make_blockout_campaign(root, objectives=[{"type": "interact"}], detail_plan=True)
        tree = make_blockout_build(
            root, inputs=("quests.json", "site-plan.json", "detail-plan.json"), **kw
        )
        return camp, tree

    camp, tree = build("one-massed", massed=("node/loft",))
    proc = stage(camp, tree, green_ledger(tmp_path))
    assert proc.returncode == 1, proc.stderr
    assert "`node/loft`" in proc.stderr and "a stand-in never ships" in proc.stderr
    assert not (tree / "staging-admission.json").exists()

    camp, tree = build("all-bound", massed=())
    proc = stage(camp, tree, green_ledger(tmp_path))
    assert proc.returncode == 0, proc.stderr

    camp, tree = build("line-perturbed", massed=(), line_count=1)
    proc = stage(camp, tree, green_ledger(tmp_path))
    assert proc.returncode == 1, proc.stderr
    assert "counts 1 place(s)" in proc.stderr

    camp, tree = build("no-record", massed=None)
    proc = stage(camp, tree, green_ledger(tmp_path))
    assert proc.returncode == 1, proc.stderr
    assert "no readable `validation/blockout.json`" in proc.stderr


def test_either_instrument_alone_names_a_blockout(gate, tmp_path):
    """Fail closed: the answer refuses, so a disagreement refuses. A source with
    no detail plan beside a build that claims one, and a since-detailed source
    beside a build compiled before it was detailed, are both blockouts."""
    src_says = tmp_path / "src"
    src_says.mkdir()
    camp = make_blockout_campaign(src_says)
    build = make_blockout_build(
        src_says, inputs=("quests.json", "site-plan.json", "detail-plan.json")
    )
    assert gate.Subject(camp, build).pre_detail is True

    manifest_says = tmp_path / "manifest"
    manifest_says.mkdir()
    camp = make_blockout_campaign(manifest_says, detail_plan=True)
    build = make_blockout_build(manifest_says)
    assert gate.Subject(camp, build).pre_detail is True
    assert "compiled from `site-plan.json`" in gate.Subject(camp, build).blockout_witness()

    areas = tmp_path / "areas"
    areas.mkdir()
    plain = make_campaign(areas, objectives=[{"type": "talk-to"}])
    assert gate.Subject(plain, make_build(areas)).pre_detail is False


def test_an_override_reaches_the_blockout_refusal_and_lists_it(gate, tmp_path):
    """`--stage-anyway` overrides the blockout refusal, naming it."""
    camp = make_blockout_campaign(tmp_path, objectives=[{"type": "interact"}])
    tree = make_blockout_build(tmp_path)
    proc = stage(
        camp, tree, green_ledger(tmp_path),
        "--stage-anyway", "a session that wants the blockout served",
    )
    assert proc.returncode == 0, proc.stderr
    assert "OVERRODE not stageable" in proc.stderr
    token = json.loads((tree / "staging-admission.json").read_text())
    assert token["overridden"] is True
    assert any("pre-detail blockout" in r for r in token["override"]["refusals"])


def test_a_refusal_removes_a_stale_token(gate, tmp_path):
    camp = make_blockout_campaign(tmp_path, objectives=[{"type": "interact"}])
    tree = make_blockout_build(tmp_path)
    (tree / "staging-admission.json").write_text("{}")
    assert stage(camp, tree, green_ledger(tmp_path)).returncode == 1
    assert not (tree / "staging-admission.json").exists()

# ---------------------------------------------------------------------------
# An ABSENT optional stage document: "this campaign declares none" vs
# "I could not read one"
#
# Five of the eleven stage documents are optional (`compiler::load`), so a
# campaign that ships no `world-edits.json` is not a campaign missing a
# document. The probe used to answer `None` for both readings, which reported
# MISSING-CHECK — a promise nobody keeps — against a campaign whose only
# offence was declaring no edit stage.
#
# The fact that separates them is the COMPILER's, never the filesystem's:
# `manifest.json` `inputs` is written from the bytes `load_campaign_dir`
# actually read. A directory or an unreadable file standing where a document
# belongs is exactly what a broken campaign looks like on disk, and
# `load::optional` treats ONLY `NotFound` as absent — so such a campaign does
# not build, has no manifest, and can never present this witness. Every test
# below drives that in both directions.
# ---------------------------------------------------------------------------


OPTIONAL_DOC_ROW = {
    "id": "w",
    "finding": "f",
    "carrier": {"kind": "dw", "code": LIVE_CODE},
    "binding": {
        "kind": "dsl",
        "files": ["world-edits.json"],
        "match": {"prefix": {"id": "batch/"}},
    },
}


def test_a_document_no_build_input_names_is_a_measured_zero(gate, tmp_path):
    """The compiler compiled this world and read no such document, so the
    campaign declares none — a count, not a shrug."""
    camp = make_blockout_campaign(tmp_path)
    build = make_blockout_build(tmp_path)
    count, detail = gate.probe(OPTIONAL_DOC_ROW["binding"], gate.Subject(camp, build))
    assert count == 0, detail
    assert "manifest.json inputs" in detail


def test_the_same_document_in_the_manifest_is_missing_check(gate, tmp_path):
    """ONE variable: the compiler DID read a world-edits document. The campaign
    source is byte-identical to the test above, and the exemption vanishes.

    This is the perturbation the widening is the only thing that could answer
    differently, and it fails in the refusing direction: a document the
    compiler read and this gate cannot parse is format rot, which the probe had
    no way to report at all before."""
    camp = make_blockout_campaign(tmp_path)
    build = make_blockout_build(
        tmp_path, inputs=("quests.json", "site-plan.json", "world-edits.json")
    )
    r = adjudicate_on(gate, camp, build, OPTIONAL_DOC_ROW)
    assert r["verdict"] == "MISSING-CHECK"
    assert r["verdict"] in gate.RED_VERDICTS


def test_a_build_that_cannot_say_what_it_read_fails_closed(gate, tmp_path):
    """No manifest = no witness. "I could not look" is restored, not guessed.

    The row's carrier is a tool here: a `dw` carrier is refused on the same
    missing manifest before the probe runs (no manifest names the engine that
    built the tree), and the probe's own refusal is the subject."""
    camp = make_blockout_campaign(tmp_path)
    build = make_build(tmp_path, with_manifest=False)
    row = dict(OPTIONAL_DOC_ROW, carrier={"kind": "tool", "script": "creator/staging-gate.py"})
    r = adjudicate_on(gate, camp, build, row)
    assert r["verdict"] == "MISSING-CHECK"
    assert "cannot say which documents the compiler read" in r["detail"]


def test_a_manifest_with_no_inputs_object_fails_closed(gate, tmp_path):
    """A manifest whose `inputs` is not a mapping answers nothing, and
    answering nothing is not the same as answering zero."""
    camp = make_blockout_campaign(tmp_path)
    build = make_blockout_build(tmp_path)
    (build / "manifest.json").write_text(manifest(inputs="gone", outputs={}))
    r = adjudicate_on(gate, camp, build, OPTIONAL_DOC_ROW)
    assert r["verdict"] == "MISSING-CHECK"


def test_the_measured_zero_is_adjudicated_unchanged_on_an_assembled_campaign(gate, tmp_path):
    """The widening adds NO verdict of its own. The zero is handed to the
    unchanged adjudication, and that is the counted `INAPPLICABLE` exactly as
    every other measured zero of a class is."""
    camp = make_campaign(tmp_path, objectives=[{"type": "talk-to"}])
    build = make_build(tmp_path)
    (build / "manifest.json").write_text(
        manifest(inputs={"quests.json": "0" * 8}, outputs={})
    )
    r = adjudicate_on(gate, camp, build, OPTIONAL_DOC_ROW)
    assert r["verdict"] == "INAPPLICABLE"
    assert r["binding"] == 0


def test_a_present_document_never_reaches_the_branch(gate, tmp_path):
    """Nothing changes for a campaign that HAS the document: it is read and
    counted, and the manifest is not consulted."""
    camp = make_blockout_campaign(tmp_path)
    (camp / "world-edits.json").write_text(
        json.dumps(
            {
                "dsl_version": "0.14.0",
                "stage": "world-edits",
                "content": {"batches": [{"id": "batch/one"}]},
            }
        )
    )
    build = make_blockout_build(tmp_path)  # manifest deliberately does NOT list it
    r = adjudicate_on(gate, camp, build, OPTIONAL_DOC_ROW)
    assert r["verdict"] == "BOUND"
    assert r["binding"] == 1


def test_a_dsl_probe_may_not_name_a_document_this_gate_cannot_read(gate, tmp_path):
    """The guard that keeps the widening honest. A mistyped filename is in no
    build's inputs, so it would measure zero on every campaign forever — a
    check gone quiet, which is exactly what this tool exists to expose. It is a
    load-time refusal, so it reaches every campaign before any verdict."""
    good = {
        "findings": [
            dict(OPTIONAL_DOC_ROW, applies_when={
                "kind": "dsl", "files": ["quests.json"], "match": {"eq": {"type": "x"}},
            })
        ]
    }
    p = tmp_path / "ok.json"
    p.write_text(json.dumps(good))
    assert gate.load_ledger(p)["findings"], "the well-formed ledger must load"

    for key in ("binding", "applies_when"):
        bad = json.loads(json.dumps(good))
        bad["findings"][0][key] = {
            "kind": "dsl", "files": ["worldedits.json"], "match": {"prefix": {"id": "batch/"}},
        }
        q = tmp_path / f"bad-{key}.json"
        q.write_text(json.dumps(bad))
        with pytest.raises(ValueError, match="not a stage document this gate reads"):
            gate.load_ledger(q)


# ---------------------------------------------------------------------------
# `any_of` — a disjunction of PREDICATES
#
# A general form can name a population the DSL spells more than one way, and a
# predicate language that can only AND forces such a row to quantify over a
# wider class than its own general form is about. Each clause is driven both
# ways, plus the two shapes that would make the disjunction a way around a
# rule: an empty arm list, and an arm that is not identity-shaped.
# ---------------------------------------------------------------------------


ANY_OF = {"any_of": [{"eq": {"type": "kill"}}, {"prefix": {"id": "ambush/"}}]}


def test_any_of_matches_a_node_that_satisfies_one_arm(gate):
    assert gate._matches({"type": "kill"}, ANY_OF) is True
    assert gate._matches({"id": "ambush/west-bay"}, ANY_OF) is True


def test_any_of_refuses_a_node_that_satisfies_none(gate):
    """The narrowing direction: a staged puppet is in neither arm."""
    assert gate._matches({"type": "spawn-actor", "actor": "actor/a"}, ANY_OF) is False
    assert gate._matches({"id": "actor/captain"}, ANY_OF) is False


def test_an_arm_list_is_anded_with_the_rest_of_the_clauses(gate):
    """`any_of` narrows; it never widens what the other clauses already said."""
    pred = dict(ANY_OF, has=["id"])
    assert gate._matches({"type": "kill", "id": "obj/a"}, pred) is True
    assert gate._matches({"type": "kill"}, pred) is False


def test_an_empty_arm_list_names_nothing_rather_than_everything(gate):
    """The failure mode a disjunction invites: `{}` matches every node, so an
    empty `any_of` must be the opposite of an absent one."""
    assert gate._matches({"type": "kill"}, {"any_of": []}) is False
    assert gate.describe({"any_of": []}) == "[nothing]"


def test_a_disjunction_inherits_the_identity_shape_of_its_arms(gate):
    """`probe_is_self_measuring`'s rule, driven through the new clause: a zero
    answers the precondition question by itself only where every arm counts the
    object class ITSELF. One declaration-shaped arm withdraws the claim, and so
    does an arm list that selects nothing."""
    dsl = {"kind": "dsl", "files": ["quests.json"]}
    assert gate.probe_is_self_measuring(dict(dsl, match=ANY_OF), None) is True
    withdrawn = {"any_of": [{"eq": {"type": "kill"}}, {"has": ["tier"]}]}
    assert gate.probe_is_self_measuring(dict(dsl, match=withdrawn), None) is False
    assert gate.probe_is_self_measuring(dict(dsl, match={"any_of": []}), None) is False


def test_describe_names_the_disjunction_in_the_report(gate):
    """A binding count is only a fact about the campaign if the report says
    which class was counted."""
    assert gate.describe(ANY_OF) == "[one of [type=kill], [id~ambush/*]]"


def test_a_predicate_clause_this_matcher_ignores_is_refused_at_load(gate, tmp_path):
    """An unrecognised key restricts NOTHING — `_matches` skips it — so a
    misspelled clause counts every node in the document while describing itself
    as something narrower: the widest population under the narrowest
    description. Refused at load, for every campaign, before any verdict; and
    refused inside an arm, which is the place a reader is least likely to
    look."""
    def ledger(match):
        return {
            "findings": [
                {
                    "id": "x",
                    "finding": "f",
                    "carrier": {"kind": "dw", "code": LIVE_CODE},
                    "binding": {"kind": "dsl", "files": ["quests.json"], "match": match},
                }
            ]
        }

    ok = tmp_path / "ok.json"
    ok.write_text(json.dumps(ledger(ANY_OF)))
    assert gate.load_ledger(ok)["findings"], "every clause here is implemented"

    for match in ({"pfefix": {"id": "actor/"}}, {"any_of": [{"eq_": {"type": "kill"}}]}):
        bad = tmp_path / "bad.json"
        bad.write_text(json.dumps(ledger(match)))
        with pytest.raises(ValueError, match="does not implement"):
            gate.load_ledger(bad)


# ---------------------------------------------------------------------------
# The LIVE ledger's preconditions, driven over synthetic campaigns
#
# The tests above prove the mechanism. These prove the DATA: each
# `applies_when` added to the live ledger must go non-zero on a campaign that
# declares the carrier the engine says the check quantifies over, and zero on
# one that does not. A precondition that can only measure zero is an exemption
# a row grants itself with extra steps.
# ---------------------------------------------------------------------------


def live_rows(gate, ids):
    doc = gate.load_ledger(gate.DEFAULT_LEDGER)
    rows = {r["id"]: r for r in doc["findings"] if r["id"] in ids}
    assert set(rows) == set(ids), f"live ledger is missing {set(ids) - set(rows)}"
    return rows


def held_build(tmp_path, where, lines):
    """A build tree whose datapack holds one function with these lines."""
    b = tmp_path / where / "out"
    fn = b / "datapack" / "data" / "c" / "function"
    fn.mkdir(parents=True)
    (b / "validation").mkdir()
    (fn / "tick.mcfunction").write_text("\n".join(lines) + "\n")
    (b / "manifest.json").write_text(manifest())
    return b


def test_the_live_item_gate_precondition_counts_item_gates_not_interacts(gate, tmp_path):
    """`DW0849`'s catalogue row states its own binding: *interact objectives
    declaring requires_item* — and the class `isl-02` and `isl-41` are about is
    exactly those, because an `interact` with no `requires_item` completes on
    any click: it has no item for a class to be unable to bring and no hand to
    read. So the precondition is the item-gate class itself, counted in the
    BUILD by the server's own adjudication of one (`if items entity @s
    weapon.mainhand`), an instrument that shares nothing with the source-side
    binding. Driven in all three directions."""
    rows = live_rows(gate, {"isl-02", "isl-41"})
    aw = rows["isl-02"]["applies_when"]
    assert rows["isl-41"]["applies_when"] == aw, "one class, one precondition"

    gated = 'execute as @a[scores={dw.i_o=1..}] if items entity @s weapon.mainhand minecraft:trial_key run function c:o'
    ungated = "execute as @a[scores={dw.i_o=1..}] run function c:o"
    # A held item put in a hand is not a gate on one: the preamble's
    # `item replace` names the slot and must not count.
    preamble = "item replace entity @a[tag=dw_t,limit=1] weapon.mainhand with minecraft:trial_key"

    (tmp_path / "gate").mkdir()
    (tmp_path / "plain").mkdir()
    item_gate = make_campaign(
        tmp_path / "gate",
        objectives=[{"type": "interact", "requires_item": "minecraft:trial_key"}],
    )
    plain = make_campaign(tmp_path / "plain", objectives=[{"type": "interact"}])
    with_test = held_build(tmp_path, "b1", [gated])
    without_test = held_build(tmp_path, "b2", [ungated, preamble])

    assert gate.probe(aw, gate.Subject(plain, with_test))[0] == 1
    assert gate.probe(aw, gate.Subject(plain, without_test))[0] == 0

    for r in rows.values():
        # The campaign declares the gate: bound, whatever the build says.
        assert adjudicate_on(gate, item_gate, with_test, r)["verdict"] == "BOUND"
        # One interact, no item gate, no held-item test emitted: the class
        # measures zero — the shape of a one-capability demo level.
        v = adjudicate_on(gate, plain, without_test, r)
        assert (v["verdict"], v["binding"], v["precondition"]) == ("INAPPLICABLE", 0, 0), v
        # The build adjudicates a held item the source binding does not count:
        # an item gate the check does not read. Refused.
        assert adjudicate_on(gate, plain, with_test, r)["verdict"] == "UNBOUND"


def test_the_item_gate_precondition_reads_the_spelling_the_emitter_is_held_to(gate):
    """The precondition is a build-side probe, so it is only as good as its
    agreement with the emitter. `crates/delvec/tests/it/v07_held_item.rs` is what
    holds the emitter to the spelling of the held-item completion gate; the
    probe has to match that exact sentence, or a change to the emitter would
    silently turn every precondition zero and every demo-shaped zero into a
    pass. Read from the Rust test, never restated here."""
    import re

    row = live_rows(gate, {"isl-02"})["isl-02"]
    rust = (REPO_ROOT / "crates" / "delvec" / "tests" / "it" / "v07_held_item.rs").read_text()
    asserted = re.findall(r'gate\.contains\(&format!\("([^"]*weapon\.mainhand[^"]*)"', rust)
    assert len(asserted) == 1, asserted
    item = re.search(r'const ITEM: &str = "([^"]+)"', rust).group(1)
    line = "execute as @a[scores={dw.i_o=1..}] " + asserted[0].replace("{ITEM}", item) + " run function c:o"
    assert re.search(row["applies_when"]["contains"], line), (row["applies_when"], line)


def test_the_live_flag_gate_precondition_counts_what_the_emission_binds(gate, tmp_path):
    """`compiler::emit` writes `verb_flag_gate` for the first `collect` or
    `interact` objective carrying `requires_flags`, and for nothing else. So
    the class is those objectives: an effect guard (`on_complete[].when`) or a
    flag-gated `talk-to` is never given the template, and counting it made a
    branching campaign UNBOUND with no authoring act that clears it. Driven
    both ways, then through the row's verdict in both directions."""
    row = live_rows(gate, {"hv-04"})["hv-04"]
    aw = row["applies_when"]
    flag = ["flag/f"]

    def quests(where, objectives, on_complete=None):
        d = tmp_path / where
        d.mkdir(parents=True, exist_ok=True)
        quest = {"id": "quest/a", "objectives": objectives}
        if on_complete is not None:
            quest["on_complete"] = on_complete
        (d / "quests.json").write_text(
            json.dumps(
                {
                    "dsl_version": FIXTURE_DSL_VERSION,
                    "stage": "quests",
                    "content": {"quests": [quest]},
                }
            )
        )
        return d

    guarded_endings = quests(
        "guards",
        [{"type": "talk-to"}, {"type": "reach-anchor"}],
        on_complete=[
            {"type": "campaign-complete", "when": {"requires_flags": flag}},
            {"type": "campaign-complete", "when": {"requires_flags": ["flag/g"]}},
        ],
    )
    gated_talk = quests("talk", [{"type": "talk-to", "requires_flags": flag}])
    gated_interact = quests("interact", [{"type": "interact", "requires_flags": flag}])
    gated_collect = quests("collect", [{"type": "collect", "requires_flags": flag}])
    plain_interact = quests("plain", [{"type": "interact"}])

    build = make_build(tmp_path / "none")
    counts = {
        name: gate.probe(aw, gate.Subject(d, build))[0]
        for name, d in (
            ("guards", guarded_endings),
            ("talk", gated_talk),
            ("interact", gated_interact),
            ("collect", gated_collect),
            ("plain", plain_interact),
        )
    }
    assert counts == {"guards": 0, "talk": 0, "interact": 1, "collect": 1, "plain": 0}, counts

    # The campaign the old quantifier refused: guarded endings, no objective
    # the emission binds. Its zero is the class measuring zero, never a red.
    r = adjudicate_on(gate, guarded_endings, build, row)
    assert r["verdict"] not in gate.RED_VERDICTS, r

    # And the check is not weakened: an objective the emission DOES bind, with
    # no template in the build, is still refused ...
    assert adjudicate_on(gate, gated_interact, build, row)["verdict"] == "UNBOUND"

    # ... and the same campaign goes green once the template is there.
    emitted = make_build(tmp_path / "emitted")
    fn = emitted / "packtest-datapack" / "data" / "d" / "test" / "verb_flag_gate.mcfunction"
    fn.parent.mkdir(parents=True)
    fn.write_text("# test\n")
    r = adjudicate_on(gate, gated_interact, emitted, row)
    assert (r["verdict"], r["binding"]) == ("BOUND", 1), r


def test_the_live_flask_precondition_binds_on_a_potion_bearing_kit_item(gate, tmp_path):
    """`DW0487` fires on a POTION-BEARING kit item, and the carriers are the
    four ids of `dsl::class::POTION_BEARING_ITEMS` — in both the namespaced
    and bare forms `is_potion_bearing_item` normalises. A leather boot cannot
    carry a placeholder-flask defect, which is why the precondition is those
    four items and not "kit items"."""
    rows = live_rows(gate, {"isl-05", "bell-16"})
    aw = rows["isl-05"]["applies_when"]
    assert aw == rows["bell-16"]["applies_when"], "one rule, one precondition"

    build = make_build(tmp_path)

    def classes(where, kit):
        d = tmp_path / where
        d.mkdir(parents=True, exist_ok=True)
        (d / "classes.json").write_text(
            json.dumps(
                {
                    "dsl_version": "0.14.0",
                    "stage": "classes",
                    "content": {"classes": [{"id": "class/a", "kit": kit}]},
                }
            )
        )
        return d

    bare = classes("bare", [{"item": "potion", "count": 1}])
    full = classes("full", [{"item": "minecraft:splash_potion", "count": 1}])
    none = classes("none", [{"item": "minecraft:bread", "count": 3}])
    counts = {
        w: gate.probe(aw, gate.Subject(d, build))[0]
        for w, d in (("bare", bare), ("full", full), ("none", none))
    }
    assert counts == {"bare": 1, "full": 1, "none": 0}, counts


def test_the_live_container_preconditions_do_not_count_a_body_drop(gate, tmp_path):
    """`isl-33` (DW0438) and `isl-53` (DW0861) are about a collect's container:
    the one it adopts, or the chest the compiler stamps at `anchor` when it
    adopts none. A `dropped_by` collect has neither — the item comes off a
    wave's body, no chest is placed, and `container` beside it is DW0492 — so
    it cannot carry either class. The narrowing is driven toward the vacuous
    shape: strip `dropped_by` from the same collect and both rows red, because
    the compiler would now stamp a chest nothing checks."""
    rows = live_rows(gate, {"isl-33", "isl-53"})
    aw = rows["isl-33"]["applies_when"]
    assert aw == rows["isl-53"]["applies_when"], "one class, one precondition"

    base = {"type": "collect", "id": "obj/take", "item": "minecraft:bell", "anchor": "anchor/a"}
    shapes = {
        "dropped": [{**base, "dropped_by": "wave/w"}],
        "plain": [dict(base)],
        "explicit-null": [{**base, "dropped_by": None}],
        "adopted": [{**base, "holder": "anchor/barrel"}],
        "none": [{"type": "interact"}],
    }
    build = make_build(tmp_path / "out")
    camps = {}
    for name, objectives in shapes.items():
        (tmp_path / name).mkdir()
        camps[name] = make_campaign(tmp_path / name, objectives=objectives)
    counts = {n: gate.probe(aw, gate.Subject(d, build))[0] for n, d in camps.items()}
    # `dropped_by: null` is what the DSL's `Option` reads as absent, so the
    # predicate reads it the same way.
    assert counts == {
        "dropped": 0, "plain": 1, "explicit-null": 1, "adopted": 1, "none": 0,
    }, counts

    for rid, row in rows.items():
        dropped = adjudicate_on(gate, camps["dropped"], build, row)
        assert (dropped["verdict"], dropped["precondition"]) == ("INAPPLICABLE", 0), (rid, dropped)
        # The planted defect-carrying shape: a collect with neither
        # `container` nor `dropped_by` — the compiler's own chest.
        plain = adjudicate_on(gate, camps["plain"], build, row)
        assert plain["verdict"] == "UNBOUND", (rid, plain)
        adopted = adjudicate_on(gate, camps["adopted"], build, row)
        assert (adopted["verdict"], adopted["binding"]) == ("BOUND", 1), (rid, adopted)


def sight_campaign(tmp_path, where, *, quest_effects=(), dialogue_effects=None, areas=()):
    """A campaign with one cutscene and whatever sight grants the case names."""
    d = tmp_path / where
    d.mkdir(parents=True, exist_ok=True)
    (d / "world.json").write_text(
        json.dumps(
            {
                "dsl_version": FIXTURE_DSL_VERSION,
                "stage": 1,
                "content": {"title": "t", "areas": [{"id": "area/a", **a} for a in areas]},
            }
        )
    )
    quest = {
        "id": "quest/a",
        "objectives": [{"type": "interact", "id": "obj/a"}],
        "on_complete": [{"type": "cutscene", "shots": []}, *quest_effects],
    }
    (d / "quests.json").write_text(
        json.dumps(
            {
                "dsl_version": FIXTURE_DSL_VERSION,
                "stage": 5,
                "content": {"quests": [quest]},
            }
        )
    )
    if dialogue_effects is not None:
        (d / "dialogue.json").write_text(
            json.dumps(
                {
                    "dsl_version": FIXTURE_DSL_VERSION,
                    "stage": "dialogue",
                    "content": {
                        "dialogues": [
                            {
                                "npc": "npc/a",
                                "root": "dlg/r",
                                "nodes": [
                                    {
                                        "id": "dlg/r",
                                        "text": "t",
                                        "options": [{"label": "l", "effects": list(dialogue_effects)}],
                                    }
                                ],
                            }
                        ]
                    },
                }
            )
        )
    return d


def test_the_live_sight_precondition_counts_grants_not_cameras(gate, tmp_path):
    """`isl-52`'s general form quantifies over a GRANTED sight effect: it must
    outlast any camera it can overlap. A cutscene with no sight effect granted
    anywhere has nothing to expire on screen, so a camera alone is not the
    class. A grant is, wherever an effect list can carry it (quests.json and
    dialogue.json are the only stages with effect roots), in the namespaced and
    bare forms `give-effect` normalises. A wave mob's `effects[]` entry names an
    effect on a MOB and carries no `type`, so it is not counted.

    The row's binding IS the class (spec-0085 gave the `give-effect` half its
    check, `DW0944`, carried with the derived mitigation lease by one invariant
    test), so a grant binds and a camera alone is INAPPLICABLE. Driven toward
    the vacuous shape — the binding narrowed back to `mitigation` alone — the
    author-timed grants go UNBOUND again, which is the state before the check
    existed."""
    row = live_rows(gate, {"isl-52"})["isl-52"]
    aw = row["binding"]
    nv = {"type": "give-effect", "effect": "minecraft:night_vision", "seconds": 5}
    build = make_build(tmp_path / "out")
    camps = {
        "camera-only": sight_campaign(tmp_path, "camera-only"),
        "mob-effect": sight_campaign(
            tmp_path,
            "mob-effect",
            quest_effects=[
                {
                    "type": "spawn-wave",
                    "mobs": [{"effects": [{"effect": "minecraft:night_vision"}]}],
                }
            ],
        ),
        "give-nv": sight_campaign(tmp_path, "give-nv", quest_effects=[nv]),
        "bare-blindness-in-dialogue": sight_campaign(
            tmp_path,
            "bare-blindness-in-dialogue",
            dialogue_effects=[{"type": "give-effect", "effect": "blindness", "seconds": 5}],
        ),
        "not-a-sight-effect": sight_campaign(
            tmp_path,
            "not-a-sight-effect",
            quest_effects=[{"type": "give-effect", "effect": "minecraft:slowness", "seconds": 5}],
        ),
        "mitigated": sight_campaign(tmp_path, "mitigated", areas=[{"mitigation": "night-vision"}]),
    }
    counts = {n: gate.probe(aw, gate.Subject(d, build))[0] for n, d in camps.items()}
    assert counts == {
        "camera-only": 0,
        "mob-effect": 0,
        "give-nv": 1,
        "bare-blindness-in-dialogue": 1,
        "not-a-sight-effect": 0,
        "mitigated": 1,
    }, counts

    only = adjudicate_on(gate, camps["camera-only"], build, row)
    assert only["verdict"] == "INAPPLICABLE", only
    for name in ("give-nv", "bare-blindness-in-dialogue", "mitigated"):
        r = adjudicate_on(gate, camps[name], build, row)
        assert (r["verdict"], r["binding"]) == ("BOUND", 1), (name, r)

    # The vacuous shape: the binding narrowed to `mitigation`, with the grants
    # kept as the precondition — what the row was before `DW0944`.
    narrowed = dict(row)
    narrowed["binding"] = {
        "files": ["world.json"],
        "kind": "dsl",
        "match": {"has": ["mitigation"]},
    }
    narrowed["applies_when"] = aw
    for name in ("give-nv", "bare-blindness-in-dialogue"):
        r = adjudicate_on(gate, camps[name], build, narrowed)
        assert r["verdict"] == "UNBOUND", (name, r)


def test_describe_names_an_absent_field_in_words(gate):
    assert gate.describe({"eq": {"type": "collect", "dropped_by": None}}) == (
        "[type=collect, dropped_by:absent]"
    )


def test_the_live_difficulty_precondition_binds_on_a_declaring_world(gate, tmp_path):
    """`emit.rs` emits the `declared_difficulty` PackTest only
    `if let Some(diff) = declared_difficulty(c)`, so the class that check
    quantifies over is campaigns declaring `world.difficulty` — absent, the
    compiler's historical derivation ships and there is no declaration for a
    server configuration to be emitted from. `WorldContent.difficulty` is the
    only `difficulty` field in the DSL, so the `has` predicate is unambiguous.
    Driven both ways, and then through the row's verdict."""
    row = live_rows(gate, {"tm-03"})["tm-03"]
    aw = row["applies_when"]

    def world(where, content):
        d = tmp_path / where
        d.mkdir(parents=True, exist_ok=True)
        (d / "world.json").write_text(
            json.dumps({"dsl_version": "0.14.0", "stage": 1, "content": content})
        )
        return d

    declaring = world("yes", {"title": "t", "difficulty": "hard"})
    deriving = world("no", {"title": "t"})
    build = make_build(tmp_path)
    n_yes = gate.probe(aw, gate.Subject(declaring, build))[0]
    n_no = gate.probe(aw, gate.Subject(deriving, build))[0]
    assert (n_yes, n_no) == (1, 0)

    # And the verdict follows: a campaign that DECLARES a difficulty whose
    # build emitted no PackTest for it is the check going quiet over an object
    # it should have something to say about.
    assert adjudicate_on(gate, declaring, build, row)["verdict"] == "UNBOUND"


def dialogue_campaign(tmp_path, where, nodes):
    d = tmp_path / where
    d.mkdir(parents=True, exist_ok=True)
    (d / "dialogue.json").write_text(
        json.dumps(
            {
                "dsl_version": FIXTURE_DSL_VERSION,
                "stage": "dialogue",
                "content": {"dialogues": [{"npc": "npc/a", "root": "dlg/r", "nodes": nodes}]},
            }
        )
    )
    return d


def test_the_live_label_precondition_binds_on_a_dialogue_node(gate, tmp_path):
    """`DW0331` and `DW0205` both read an option `label`, which is a
    declaration INSIDE a dialogue node — so the zero is ambiguous and the rows
    owed a precondition. The carriers are the nodes themselves, whose id form
    `dlg/<kebab>` is what `DW0110` enforces. Driven both ways, then through
    the verdict that matters: a campaign with dialogue whose options carry no
    label is the check going quiet over objects it should have something to
    say about."""
    rows = live_rows(gate, {"hv-07", "isl-49", "isl-55"})
    aw = rows["hv-07"]["applies_when"]
    assert all(r["applies_when"] == aw for r in rows.values()), "one class, one precondition"

    labelled = dialogue_campaign(
        tmp_path, "yes", [{"id": "dlg/r", "text": "t", "options": [{"label": "go"}]}]
    )
    unlabelled = dialogue_campaign(tmp_path, "mute", [{"id": "dlg/r", "text": "t"}])
    silent = dialogue_campaign(tmp_path, "none", [])
    build = make_build(tmp_path)
    counts = {
        w: gate.probe(aw, gate.Subject(d, build))[0]
        for w, d in (("yes", labelled), ("mute", unlabelled), ("none", silent))
    }
    assert counts == {"yes": 1, "mute": 1, "none": 0}, counts

    for r in rows.values():
        assert adjudicate_on(gate, labelled, build, r)["verdict"] == "BOUND"
        assert adjudicate_on(gate, unlabelled, build, r)["verdict"] == "UNBOUND"
        assert adjudicate_on(gate, silent, build, r)["verdict"] == "INAPPLICABLE"


def actor_campaign(tmp_path, where, *, equipment_in_quests=False, equipment_in_npcs=False,
                   equipment_predicate_in_content=False):
    """A campaign of two actors, with the equipment block declared where the test says."""
    d = tmp_path / where
    d.mkdir(parents=True, exist_ok=True)
    if equipment_predicate_in_content:
        # The game's own entity predicate, which names an `equipment` map of its own.
        p = d / "content" / "predicate" / "holds_a_sword.json"
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(
            json.dumps(
                {
                    "condition": "minecraft:entity_properties",
                    "entity": "this",
                    "predicate": {"equipment": {"mainhand": {"items": "minecraft:iron_sword"}}},
                }
            )
        )
    actors = [{"id": "actor/a"}, {"id": "actor/b"}]
    if equipment_in_quests:
        actors[0]["equipment"] = {"head": "minecraft:iron_helmet"}
    (d / "quests.json").write_text(
        json.dumps(
            {
                "dsl_version": FIXTURE_DSL_VERSION,
                "stage": 5,
                "content": {"quests": [], "actors": actors},
            }
        )
    )
    if equipment_in_npcs:
        (d / "npcs.json").write_text(
            json.dumps(
                {
                    "dsl_version": FIXTURE_DSL_VERSION,
                    "stage": "npcs",
                    "content": {"npcs": [{"id": "npc/a", "equipment": {"head": "minecraft:iron_helmet"}}]},
                }
            )
        )
    return d


def test_the_live_equipment_row_counts_the_declaration_not_the_body(gate, tmp_path):
    """An actor that wears nothing carries no equipment-slot defect: the
    declaration is optional by design, and a campaign that makes none is a
    declaration of zero objects, which passes with its count stated. The row's
    precondition is the equipment block itself, walked across every stage
    document, so it answers the question the binding's walk of `quests.json`
    cannot ask of itself — did the campaign declare equipment where that walk
    did not look? A file under `content/` is the game's own vocabulary, read by
    the game: an entity predicate's `equipment` there is not the engine's
    block. Four subjects, one variable each."""
    row = live_rows(gate, {"doune-04"})["doune-04"]
    build = make_build(tmp_path)
    bare = actor_campaign(tmp_path, "bare")
    worn = actor_campaign(tmp_path, "worn", equipment_in_quests=True)
    unseen = actor_campaign(tmp_path, "unseen", equipment_in_npcs=True)
    vanilla = actor_campaign(tmp_path, "vanilla", equipment_predicate_in_content=True)

    # Actors exist, none wears anything: the zero is measured, not refused.
    r = adjudicate_on(gate, bare, build, row)
    assert r["verdict"] == "INAPPLICABLE", r
    assert (r["binding"], r["precondition"]) == (0, 0)
    assert gate.probe({"kind": "dsl", "files": ["quests.json"], "match": {"prefix": {"id": "actor/"}}},
                      gate.Subject(bare, build))[0] == 2, "the actors the old precondition counted are there"
    # One actor wears something: bound.
    r = adjudicate_on(gate, worn, build, row)
    assert r["verdict"] == "BOUND" and r["binding"] == 1, r
    # Equipment declared in a document the binding does not read: the walk
    # counts zero, the precondition's wider walk finds it — the check is inert
    # over a declaration that exists, which is the refusal this gate is for.
    r = adjudicate_on(gate, unseen, build, row)
    assert r["verdict"] == "UNBOUND", r
    assert r["binding"] == 0 and r["precondition"] == 1
    # The game's own predicate under `content/` names an `equipment` map and no
    # body wears anything: nothing the engine's slot set governs is declared.
    assert "equipment" in (vanilla / "content" / "predicate" / "holds_a_sword.json").read_text()
    r = adjudicate_on(gate, vanilla, build, row)
    assert r["verdict"] == "INAPPLICABLE", r
    assert (r["binding"], r["precondition"]) == (0, 0)


def test_the_live_cast_precondition_counts_the_npcs_a_ledger_is_keyed_by(gate, tmp_path):
    """`DW0460`/`DW0461` read the `cast` ledger, a declaration ON a quest whose
    keys are stage-2 NPC ids (`DW0464` refuses any other). A campaign with no
    NPC has no body to misplace and no entry to owe, so the precondition counts
    the NPCs. The UNBOUND direction is the island before round 13 verbatim:
    NPCs declared, quests declared, no cast ledger counting them."""
    rows = live_rows(gate, {"isl-35", "isl-46"})
    aw = rows["isl-35"]["applies_when"]
    assert rows["isl-46"]["applies_when"] == aw, "one class, one precondition"

    build = make_build(tmp_path)

    def campaign(where, npc_ids, quest_nodes):
        d = tmp_path / where
        d.mkdir(parents=True, exist_ok=True)
        (d / "npcs.json").write_text(
            json.dumps(
                {
                    "dsl_version": FIXTURE_DSL_VERSION,
                    "stage": "npcs",
                    "content": {"npcs": [{"id": n} for n in npc_ids]},
                }
            )
        )
        (d / "quests.json").write_text(
            json.dumps(
                {"dsl_version": FIXTURE_DSL_VERSION, "stage": 5, "content": {"quests": quest_nodes}}
            )
        )
        return d

    with_cast = campaign("cast", ["npc/a"], [{"id": "quest/a", "cast": {"npc/a": {"at": "anchor/a"}}}])
    no_cast = campaign("nocast", ["npc/a"], [{"id": "quest/a", "objectives": []}])
    nobody = campaign("nobody", [], [{"id": "quest/a", "objectives": []}])
    counts = {
        w: gate.probe(aw, gate.Subject(d, build))[0]
        for w, d in (("cast", with_cast), ("nocast", no_cast), ("nobody", nobody))
    }
    assert counts == {"cast": 1, "nocast": 1, "nobody": 0}, counts

    for r in rows.values():
        assert adjudicate_on(gate, with_cast, build, r)["verdict"] == "BOUND"
        assert adjudicate_on(gate, no_cast, build, r)["verdict"] == "UNBOUND"
        # A quest and no NPC: nothing a cast ledger could be about.
        v = adjudicate_on(gate, nobody, build, r)
        assert (v["verdict"], v["binding"], v["precondition"]) == ("INAPPLICABLE", 0, 0), v


def test_the_live_prompt_precondition_binds_on_a_completable_objective(gate, tmp_path):
    """`DW0862` refuses a `hint` on an objective with no `title`, so the class
    is the objectives a prompt can be authored on. The binding pairs those
    five types with `has: [id]` — which is what keeps it off a sub-node that
    happens to carry a `type`, and also what makes the probe
    declaration-shaped. The precondition counts the types alone: a campaign
    that declares none of them cannot mislead anybody about one."""
    row = live_rows(gate, {"bell-13"})["bell-13"]
    aw = row["applies_when"]
    build = make_build(tmp_path)

    for sub in ("a", "b", "c"):
        (tmp_path / sub).mkdir()
    completable = make_campaign(tmp_path / "a", objectives=[{"id": "obj/a", "type": "collect"}])
    only_beats = make_campaign(tmp_path / "b", objectives=[{"id": "obj/a", "type": "narrate"}])
    n_yes = gate.probe(aw, gate.Subject(completable, build))[0]
    n_no = gate.probe(aw, gate.Subject(only_beats, build))[0]
    assert (n_yes, n_no) == (1, 0)

    assert adjudicate_on(gate, completable, build, row)["verdict"] == "BOUND"
    assert adjudicate_on(gate, only_beats, build, row)["verdict"] == "INAPPLICABLE"

    # The UNBOUND direction the `has: [id]` guard exists for: a node of one of
    # those types that carries no id is an anomaly, not an absence.
    anomalous = make_campaign(tmp_path / "c", objectives=[{"type": "collect"}])
    r = adjudicate_on(gate, anomalous, build, row)
    assert r["verdict"] == "UNBOUND"
    assert r["precondition"] == 1


def quests_content(tmp_path, where, content):
    d = tmp_path / where
    d.mkdir(parents=True, exist_ok=True)
    (d / "quests.json").write_text(
        json.dumps({"dsl_version": FIXTURE_DSL_VERSION, "stage": 5, "content": content})
    )
    return d


def test_the_live_timing_read_row_binds_timed_gates_only(gate, tmp_path):
    """`bell-06`'s class is a `timed-gate`, judged by DW0378. A volley is not in
    it: whether a body can dodge a hazard is the designer's call, so a campaign
    whose only repeating hazard is a volley reads INAPPLICABLE. Driven both
    ways, through the verdicts."""
    row = live_rows(gate, {"bell-06"})["bell-06"]
    assert gate.dw_codes(row["carrier"]) == ["DW0378"]
    build = make_build(tmp_path)
    volley = {
        "type": "volley",
        "from_anchor": "anchor/battery",
        "kill_zone": {"anchor": "anchor/rampart", "extent": [3, 1, 3]},
        "salvos": 3,
        "interval": 15,
    }
    camps = {
        "volley": quests_content(
            tmp_path,
            "v",
            {
                "traps": [
                    {
                        "id": "trap/rampart-volley",
                        "at": "anchor/plate",
                        "trigger": "pressure-plate",
                        "payload": [volley],
                    }
                ]
            },
        ),
        "gate": quests_content(
            tmp_path,
            "g",
            {"timed_gates": [{"id": "timed-gate/portcullis", "gate": "anchor/g",
                              "open_ticks": 60, "closed_ticks": 40}]},
        ),
        "neither": quests_content(tmp_path, "n", {"quests": []}),
    }
    verdicts = {
        k: (lambda r: (r["verdict"], r["binding"]))(
            gate.adjudicate(row, engine_of(gate), gate.Subject(d, build))
        )
        for k, d in camps.items()
    }
    assert verdicts == {
        "volley": ("INAPPLICABLE", 0),
        "gate": ("BOUND", 1),
        "neither": ("INAPPLICABLE", 0),
    }, verdicts


def test_not_in_excludes_the_values_it_names_and_keeps_an_absent_field(gate, tmp_path):
    """`not_in` is the complement of `in`, read the same way: an absent field
    is None. It must exclude exactly what it names — not be ignored, which would
    count every node — and a predicate made of it alone is refused at load,
    because it names a population only by what it is not."""
    m = {"eq": {"type": "volley"}, "not_in": {"salvos": [1]}}
    assert gate._matches({"type": "volley"}, m)
    assert gate._matches({"type": "volley", "salvos": 3}, m)
    assert not gate._matches({"type": "volley", "salvos": 1}, m)
    assert not gate._matches({"type": "collapse"}, m)
    assert "salvos∉{1}" in gate.describe(m)

    def ledger(match):
        return {
            "findings": [
                dict(
                    BOUND_ROW,
                    binding={"kind": "dsl", "files": ["quests.json"], "match": match},
                )
            ]
        }

    for alone in ({"not_in": {"salvos": [1]}}, {"any_of": [{"not_in": {"salvos": [1]}}]}):
        bad = tmp_path / "l.json"
        bad.write_text(json.dumps(ledger(alone)))
        with pytest.raises(ValueError, match="only of excluding clauses"):
            gate.load_ledger(bad)
    good = tmp_path / "g.json"
    good.write_text(json.dumps(ledger(m)))
    gate.load_ledger(good)


def test_a_dw_carrier_list_is_carried_only_while_every_code_is(gate, tmp_path):
    """A `dw` carrier may name a list — one rule per member kind of the class —
    and the row is carried only while EVERY code in it exists: losing either
    check leaves objects the binding counts with nothing judging them."""
    both = dict(BOUND_ROW, carrier={"kind": "dw", "code": [LIVE_CODE, "DW0378"]})
    r = run(gate, tmp_path, both)
    assert (r["verdict"], r["carrier"]) == ("BOUND", f"{LIVE_CODE} + DW0378")
    one_gone = dict(BOUND_ROW, carrier={"kind": "dw", "code": [LIVE_CODE, "DW9998"]})
    r = run(gate, tmp_path, one_gone)
    assert r["verdict"] == "MISSING-CHECK"
    assert "DW9998" in r["detail"]
    empty = dict(BOUND_ROW, carrier={"kind": "dw", "code": []})
    assert run(gate, tmp_path, empty)["verdict"] == "MISSING-CHECK"


def test_every_live_precondition_can_measure_non_zero(gate):
    """A precondition that no campaign shape could ever satisfy is the sixth
    vacuity mode with a probe's face on. The count below is COMPUTED from the
    ledger, never written down beside it — a constant asserted against itself
    is the vacuity this whole file exists to refuse."""
    doc = gate.load_ledger(gate.DEFAULT_LEDGER)
    rows = [r for r in doc["findings"] if r.get("applies_when") is not None]
    assert len(rows) >= 17, f"the ledger has stopped declaring preconditions: {len(rows)}"
    for r in rows:
        aw = r["applies_when"]
        assert aw != r["binding"], r["id"]
        if aw.get("kind") == "dsl":
            assert aw.get("match"), f"{r['id']}: a precondition matching anything is not one"


# ---------------------------------------------------------------------------
# A campaign that cannot be measured at all
# ---------------------------------------------------------------------------


def test_a_campaign_with_no_dsl_source_never_passes(gate, tmp_path):
    """The drowned-bell remake is in exactly this state: a design document and
    no stage JSON. A gate that shrugged at it would green-light the build this
    directive was written for."""
    empty = tmp_path / "nosrc"
    empty.mkdir()
    subj = gate.Subject(empty, make_build(tmp_path))
    r = gate.adjudicate(BOUND_ROW, engine_of(gate), subj)
    assert r["verdict"] == "NO-SOURCE"


# ---------------------------------------------------------------------------
# The ledger's own shape
# ---------------------------------------------------------------------------


def test_a_carrier_with_no_binding_probe_is_refused_outright(gate, tmp_path):
    """A carrier nobody counts is the exact vacuity this gate exists to expose,
    so it may not even be written down."""
    bad = tmp_path / "l.json"
    bad.write_text(
        json.dumps(
            {
                "findings": [
                    {"id": "x", "finding": "f", "carrier": {"kind": "dw", "code": LIVE_CODE}}
                ]
            }
        )
    )
    with pytest.raises(ValueError, match="no binding probe"):
        gate.load_ledger(bad)


def test_duplicate_finding_ids_are_refused(gate, tmp_path):
    bad = tmp_path / "l.json"
    bad.write_text(
        json.dumps({"findings": [{"id": "x", "finding": "a"}, {"id": "x", "finding": "b"}]})
    )
    with pytest.raises(ValueError, match="duplicate"):
        gate.load_ledger(bad)


def test_the_live_ledger_parses_and_every_row_is_well_formed(gate):
    """The shipped ledger is itself under test: a row that names a carrier
    without a binding probe, or reuses an id, breaks CI here rather than
    silently producing a green row."""
    doc = gate.load_ledger(gate.DEFAULT_LEDGER)
    assert len(doc["findings"]) > 50
    for r in doc["findings"]:
        if r.get("carrier") is None and r.get("disposition"):
            assert len(r.get("justification", "")) >= gate.MIN_JUSTIFICATION, r["id"]
        assert r["finding"][:1].islower() or r["finding"][:1].isupper(), r["id"]


# ---------------------------------------------------------------------------
# Admission: the part that makes the gate impossible to skip
#
# The gate shipped invoked by nothing but these tests — the UNRUN shape. What
# closes it is not a doc line but an artifact the owner-facing paths REQUIRE:
# `tools/creator/playtest-server.sh` runs the gate itself, and
# `validation/owner-play.yaml` runs `validation/staging-admission.sh` as a
# service both 25565 binders `depends_on`. These drive the real verifier
# script, so a change to the token format reds here instead of silently
# admitting an unadmitted build.
# ---------------------------------------------------------------------------

import subprocess

VERIFIER = pathlib.Path(__file__).resolve().parents[2] / "validation" / "staging-admission.sh"


def verify(tree: pathlib.Path):
    return subprocess.run(
        ["bash", str(VERIFIER), str(tree)], capture_output=True, text=True
    )


def admitted_tree(tmp_path, gate, *, overridden=False):
    """A build tree carrying a real token, minted by the real gate."""
    tree = tmp_path / "out"
    (tree / "validation").mkdir(parents=True, exist_ok=True)
    (tree / "manifest.json").write_text(manifest(outputs={"a": "b"}))
    # The engine writes its record of premises in every build of the code set
    # of spec-0147, a build that states no play included.
    (tree / "validation" / "plays.json").write_text(json.dumps({"stated": 0, "plays": []}))
    camp = make_campaign(tmp_path, objectives=[{"type": "interact"}])
    ledger = tmp_path / "led.json"
    rows = [dict(BOUND_ROW, id="ok")]
    if overridden:
        rows.append({"id": "red", "finding": "an uncovered class", "carrier": None})
    ledger.write_text(json.dumps({"findings": rows}))
    cmd = [
        sys.executable, str(SCRIPT),
        "--campaign", str(camp), "--build", str(tree), *proofs(tree), "--ledger", str(ledger),
    ]
    if overridden:
        cmd += [
            "--stage-anyway", "a deliberate look at one beat, not a QC round",
            "--acknowledge-red", "1",
        ]
    proc = subprocess.run(cmd, capture_output=True, text=True)
    assert proc.returncode == 0, proc.stderr
    return tree


def test_an_unadmitted_build_is_refused_by_the_verifier(gate, tmp_path):
    tree = tmp_path / "out"
    tree.mkdir()
    (tree / "manifest.json").write_text("{}")
    r = verify(tree)
    assert r.returncode == 1
    assert "no admission token" in r.stderr


def test_an_admitted_build_is_accepted(gate, tmp_path):
    r = verify(admitted_tree(tmp_path, gate))
    assert r.returncode == 0
    assert "admitted" in r.stderr


def test_a_refusal_revokes_an_existing_token(gate, tmp_path):
    """A tree green once and red now must not still carry its old token —
    that stale token is the bypass."""
    tree = admitted_tree(tmp_path, gate)
    assert (tree / "staging-admission.json").is_file()
    camp = tmp_path / "camp"
    red = tmp_path / "red.json"
    red.write_text(json.dumps({"findings": [{"id": "r", "finding": "uncovered", "carrier": None}]}))
    proc = subprocess.run(
        [sys.executable, str(SCRIPT), "--campaign", str(camp), "--build", str(tree), *proofs(tree),
         "--ledger", str(red)],
        capture_output=True, text=True,
    )
    assert proc.returncode == 1
    assert not (tree / "staging-admission.json").exists()
    assert verify(tree).returncode == 1


def test_a_token_minted_for_another_build_is_rejected(gate, tmp_path):
    """Run the gate green on one tree, serve another — the obvious bypass."""
    tree = admitted_tree(tmp_path, gate)
    (tree / "manifest.json").write_text(manifest(outputs={"a": "CHANGED"}))
    r = verify(tree)
    assert r.returncode == 1
    assert "DIFFERENT build tree" in r.stderr


def test_a_build_with_no_manifest_cannot_be_admitted(gate, tmp_path):
    """A clean ledger over a tree with no manifest still has nothing to bind a
    token to. The row's carrier is a tool: a `dw` carrier on the same tree is
    already red (no manifest names the engine that built it), and the subject
    here is the identity refusal a clean ledger reaches."""
    tree = tmp_path / "out"
    tree.mkdir()
    camp = make_campaign(tmp_path, objectives=[{"type": "interact"}])
    ledger = tmp_path / "led.json"
    row = dict(BOUND_ROW, id="ok", carrier={"kind": "tool", "script": "creator/staging-gate.py"})
    ledger.write_text(json.dumps({"findings": [row]}))
    proc = subprocess.run(
        [sys.executable, str(SCRIPT), "--campaign", str(camp), "--build", str(tree), *proofs(tree),
         "--ledger", str(ledger)],
        capture_output=True, text=True,
    )
    assert proc.returncode == 2
    assert "no manifest.json" in proc.stderr


def test_an_overridden_token_is_announced_not_waved_through(gate, tmp_path):
    """The banner failing open is the defect this pins: the first cut used
    BASIC sed with a `true\\|false` alternation, which matches nothing, so an
    overridden build reported as a clean one."""
    r = verify(admitted_tree(tmp_path, gate, overridden=True))
    assert r.returncode == 0
    assert "UNDER OVERRIDE" in r.stderr
    assert "not a new finding" in r.stderr
    assert "a deliberate look at one beat" in r.stderr


def test_the_override_needs_a_substantive_reason(gate, tmp_path):
    tree, camp, ledger = _red_setup(tmp_path)
    proc = _gate(tree, camp, ledger, "too busy", "1")
    assert proc.returncode == 2
    assert "needs a real reason" in proc.stderr


def test_the_override_needs_the_exact_current_red_count(gate, tmp_path):
    """A bare flag becomes habit; a number that moves cannot."""
    tree, camp, ledger = _red_setup(tmp_path)
    proc = _gate(tree, camp, ledger, "one framing check, deliberately not a QC round", "7")
    assert proc.returncode == 2
    assert "does not match" in proc.stderr
    assert not (tree / "staging-admission.json").exists()


def test_the_override_needs_no_acknowledgement_count(gate, tmp_path):
    tree, camp, ledger = _red_setup(tmp_path)
    proc = subprocess.run(
        [sys.executable, str(SCRIPT), "--campaign", str(camp), "--build", str(tree), *proofs(tree),
         "--ledger", str(ledger), "--stage-anyway", "one framing check, deliberately not a QC round"],
        capture_output=True, text=True,
    )
    assert proc.returncode == 0, proc.stderr
    assert "OVERRODE ledger" in proc.stderr


def test_the_override_with_nothing_refused_admits_and_says_it_overrode_nothing(gate, tmp_path):
    tree = tmp_path / "out"
    tree.mkdir()
    (tree / "manifest.json").write_text(manifest())
    camp = make_campaign(tmp_path, objectives=[{"type": "interact"}])
    ledger = tmp_path / "led.json"
    ledger.write_text(json.dumps({"findings": [dict(BOUND_ROW, id="ok")]}))
    proc = _gate(tree, camp, ledger, "a reason long enough to pass the floor", "0")
    assert proc.returncode == 0, proc.stderr
    assert "nothing was overridden" in proc.stderr
    assert json.loads((tree / "staging-admission.json").read_text())["overridden"] is False


def _red_setup(tmp_path):
    tree = tmp_path / "out"
    tree.mkdir()
    (tree / "manifest.json").write_text(manifest())
    camp = make_campaign(tmp_path, objectives=[{"type": "interact"}])
    ledger = tmp_path / "led.json"
    ledger.write_text(json.dumps({"findings": [{"id": "r", "finding": "uncovered", "carrier": None}]}))
    return tree, camp, ledger


def _gate(tree, camp, ledger, reason, ack):
    return subprocess.run(
        [sys.executable, str(SCRIPT), "--campaign", str(camp), "--build", str(tree), *proofs(tree),
         "--ledger", str(ledger), "--stage-anyway", reason, "--acknowledge-red", ack],
        capture_output=True, text=True,
    )


def test_the_owner_facing_paths_actually_invoke_the_gate(gate):
    """The UNRUN tripwire. This gate was correct and called by nothing; a doc
    line is not an invocation. If either owner-facing path stops requiring
    admission, that is this test, not a review someone has to remember."""
    root = pathlib.Path(__file__).resolve().parents[2]
    server = (root / "tools" / "creator" / "playtest-server.sh").read_text()
    # The invocation lives in tools/lib/playtest-image.sh (the file the playtest
    # image's inputs key hashes), inside the function the script calls.
    image_lib = (root / "tools" / "lib" / "playtest-image.sh").read_text()
    call = 'python3 "$REPO_ROOT/tools/creator/staging-gate.py"'
    assert call in image_lib, "the build-and-gate step no longer runs the gate"
    fn = image_lib.index("dw_playtest_build_and_gate() {")
    assert fn < image_lib.index(call) < image_lib.index("\n}\n", fn)
    gate_call = "\n  dw_playtest_build_and_gate\n"
    assert gate_call in server, "playtest-server.sh no longer runs the gate"
    # and it must run BEFORE the container exists, or a refusal costs a session.
    # The literal text "docker run" is not a reliable marker for that point: it
    # is also spelled inside `dw_playtest_docker_run_argv`, a TEMPLATE the
    # container's argv is built from (a seam so a unit test can assert its
    # flags — in particular the heap `-e` — without a docker on PATH), and
    # that definition sits earlier in the file than the gate call for
    # sourceability reasons unrelated to execution order. The actual creation
    # point is where the built argv is executed, which carries no literal
    # "docker run" substring at all, so that call site is the marker instead.
    create_marker = 'DOCKER_RUN_ARGV[@]}" >/dev/null'
    assert create_marker in server, (
        "the container-creation call site text moved; update this marker "
        "(tools/creator/playtest-server.sh, the line executing the built argv)"
    )
    assert server.index(gate_call) < server.index(create_marker), \
        "the gate must run before the container is created"

    owner_play = (root / "validation" / "owner-play.yaml").read_text()
    assert "staging-admission" in owner_play
    assert owner_play.count("service_completed_successfully") >= 2, \
        "both 25565-publishing services must depend on the admission check"


# ---------------------------------------------------------------------------
# The refusal is on PRESENCE, not on absence
#
# `INAPPLICABLE` stopped being a refusal, so the boundary it moved has to be
# driven from both sides — and from fixtures, never from the live ledger, so
# that what is proved is the RULE and not today's data. The class below is a
# real one: an `interact` objective declaring `requires_item`, the island's
# item-gate finding. One variable moves between the two subjects, the presence
# of an object of the class, and it decides refuse/admit.
#
# A campaign that declares no gate, no wave, no mount has used an OPTIONAL
# surface not at all, which is a design choice; a surface the DSL requires
# cannot be absent from a build that compiled at all. What must still refuse is
# the other side: the class is here and no check binds to it.
# ---------------------------------------------------------------------------


PRESENT_CLASS_ROW = {
    "id": "gate",
    "finding": "an item gate refused a player who was carrying the item",
    "carrier": {"kind": "dw", "code": LIVE_CODE},
    "binding": {
        "kind": "dsl",
        "files": ["quests.json"],
        "match": {"has": ["requires_item"]},
    },
    "applies_when": {
        "kind": "dsl",
        "files": ["quests.json"],
        "match": {"eq": {"type": "interact"}},
    },
}


def gate_cli(tmp_path, where, objectives, rows, *extra):
    """Run the real gate end to end over a fixture campaign, build and ledger."""
    root = tmp_path / where
    root.mkdir(parents=True, exist_ok=True)
    camp = make_campaign(root, objectives=objectives)
    tree = make_build(root)
    (tree / "manifest.json").write_text(
        manifest(inputs={"quests.json": "0" * 8}, outputs={"a": where})
    )
    ledger = root / "led.json"
    ledger.write_text(json.dumps({"findings": rows}))
    proc = subprocess.run(
        [sys.executable, str(SCRIPT), "--campaign", str(camp), "--build", str(tree), *proofs(tree),
         "--ledger", str(ledger), *extra],
        capture_output=True, text=True,
    )
    return proc, tree


def test_an_object_of_the_class_with_nothing_binding_still_refuses(gate, tmp_path):
    """The direction that must never soften. The campaign DECLARES an interact
    objective — an object that could carry the item-gate defect — and the
    check that would catch it counts zero of them, because the declaration it
    keys off is not there. That is the island's floor gate exactly: carriers
    present, check inert. The gate refuses, mints no token, and the verifier
    refuses the tree after it."""
    proc, tree = gate_cli(
        tmp_path, "present", [{"type": "interact"}], [dict(PRESENT_CLASS_ROW)]
    )
    assert proc.returncode == 1, proc.stdout + proc.stderr
    assert "UNBOUND" in proc.stderr
    assert not (tree / "staging-admission.json").exists()
    assert verify(tree).returncode == 1


def test_the_same_campaign_without_the_object_is_admitted(gate, tmp_path):
    """One variable moves: the interact objective is gone, so the class has no
    object in this build at all. Nothing was skipped — an optional surface was
    not used — and holding the build for it would make every small delve
    unstageable forever, for reasons about other people's campaigns."""
    proc, tree = gate_cli(
        tmp_path, "absent", [{"type": "narrate"}], [dict(PRESENT_CLASS_ROW)]
    )
    assert proc.returncode == 0, proc.stdout + proc.stderr
    token = json.loads((tree / "staging-admission.json").read_text())
    assert token["red_count"] == 0
    # Admitted, and never silent about what it could not exercise.
    assert token["inapplicable"] == ["gate"]
    assert token["inapplicable_count"] == 1
    assert "INAPPLICABLE" in proc.stderr
    assert "cannot meet them" in proc.stderr


def test_declaring_the_field_the_check_reads_binds_the_row(gate, tmp_path):
    """The third subject, so the pair above is not two ways of measuring
    nothing: declare the field and the same row is BOUND."""
    proc, tree = gate_cli(
        tmp_path,
        "bound",
        [{"type": "interact", "requires_item": "key/vault"}],
        [dict(PRESENT_CLASS_ROW)],
    )
    assert proc.returncode == 0, proc.stdout + proc.stderr
    token = json.loads((tree / "staging-admission.json").read_text())
    assert token["inapplicable_count"] == 0


def test_the_headline_counts_inapplicable_in_its_own_words(gate, tmp_path):
    """A pass that could not exercise a class must not read as coverage: the
    count is in the headline and the rows are listed under a heading that says
    what the zero means."""
    proc, _ = gate_cli(
        tmp_path, "headline", [{"type": "narrate"}], [dict(PRESENT_CLASS_ROW)]
    )
    assert proc.returncode == 0, proc.stderr
    assert "- `INAPPLICABLE`: 1 " in proc.stdout
    assert "an optional surface this campaign does not use" in proc.stdout
    assert "## Inapplicable — classes this campaign contains no object of" in proc.stdout


def test_the_verifier_announces_what_this_session_cannot_meet(gate, tmp_path):
    """The token is read where the session starts. A build admitted with
    classes it contains none of says so at boot, for the same reason the
    override banner does."""
    proc, tree = gate_cli(
        tmp_path, "banner", [{"type": "narrate"}], [dict(PRESENT_CLASS_ROW)]
    )
    assert proc.returncode == 0, proc.stderr
    r = verify(tree)
    assert r.returncode == 0
    assert "contains no object of 1 past finding class(es)" in r.stderr
    assert "never coverage" in r.stderr


def test_strict_does_not_restore_the_old_rule(gate, tmp_path):
    """`--strict` is the floor for rows a DECLARATION excused. Nothing declared
    an INAPPLICABLE row: the class measured zero across the design. A flag that
    failed on it would be "resemble the campaigns we happened to test" under
    another name."""
    proc, _ = gate_cli(
        tmp_path, "strict", [{"type": "narrate"}], [dict(PRESENT_CLASS_ROW)], "--strict"
    )
    assert proc.returncode == 0, proc.stdout + proc.stderr


# ---------------------------------------------------------------------------
# What the non-refusal is secured by: a count over the CAMPAIGN SOURCE
#
# `INAPPLICABLE` is now an admission, so the property it rests on has to be one
# the defect cannot supply. A zero counted in the BUILD tree is exactly what a
# defect manufactures — stop emitting the ledger and the class "disappears"
# from a build whose campaign still declares it. So at least one of the two
# counts must be taken over the campaign source, which only the author can
# move. Zero live ledger rows are of the refused shape today (all 94 measure
# one side over the source); it binds against the row nobody has written yet,
# and both directions are driven here.
# ---------------------------------------------------------------------------


BUILD_SIDE_PRECONDITION = {"kind": "out", "glob": "**/*.mcfunction", "contains": "wave"}
SOURCE_SIDE_PRECONDITION = {
    "kind": "dsl",
    "files": ["quests.json"],
    "match": {"eq": {"type": "volley"}},
}


def test_a_double_zero_counted_only_in_the_build_tree_refuses(gate, tmp_path):
    """An unemitted artifact whose precondition is also derived output. Both
    numbers are zero and both came from the same place the defect would act,
    so nothing here measured the campaign's declared design."""
    row = dict(
        PRESENT_CLASS_ROW,
        id="derived",
        binding={"kind": "artifact", "file": "combat-plan.json", "path": "fights.total"},
        applies_when=BUILD_SIDE_PRECONDITION,
    )
    r = run(gate, tmp_path, row, objectives=[{"type": "narrate"}])
    assert r["verdict"] == "UNBOUND"
    assert r["verdict"] in gate.RED_VERDICTS
    assert "counted in the BUILD tree" in r["detail"]


def test_moving_the_precondition_to_the_source_makes_the_absence_measured(gate, tmp_path):
    """One variable: the same binding, the same campaign, the same two zeros —
    and a precondition counted over the stage documents the author wrote."""
    row = dict(
        PRESENT_CLASS_ROW,
        id="derived",
        binding={"kind": "artifact", "file": "combat-plan.json", "path": "fights.total"},
        applies_when=SOURCE_SIDE_PRECONDITION,
    )
    r = run(gate, tmp_path, row, objectives=[{"type": "narrate"}])
    assert r["verdict"] == "INAPPLICABLE"
    assert (r["binding"], r["precondition"]) == (0, 0)


def test_the_same_demand_holds_on_the_emitted_zero_path(gate, tmp_path):
    """The other adjudication site: an `out` glob that ran and matched nothing,
    with a derived precondition. Same rule, driven separately because it is a
    different branch."""
    row = dict(
        PRESENT_CLASS_ROW,
        id="glob",
        binding={"kind": "out", "glob": "**/declared_difficulty.mcfunction"},
        applies_when=BUILD_SIDE_PRECONDITION,
    )
    r = run(gate, tmp_path, row, objectives=[{"type": "narrate"}])
    assert r["verdict"] == "UNBOUND"
    assert "counted in the BUILD tree" in r["detail"]

    sourced = dict(row, applies_when=SOURCE_SIDE_PRECONDITION)
    assert run(gate, tmp_path, sourced, objectives=[{"type": "narrate"}])["verdict"] == (
        "INAPPLICABLE"
    )


def test_a_blockout_buys_no_forgiveness_for_a_build_side_double_zero(gate, tmp_path):
    """The stage cannot answer a question nobody asked of the design, so the
    demand holds on a pre-detail blockout too."""
    row = dict(
        PRESENT_CLASS_ROW,
        id="derived",
        binding={"kind": "out", "glob": "**/declared_difficulty.mcfunction"},
        applies_when=BUILD_SIDE_PRECONDITION,
    )
    camp = make_blockout_campaign(tmp_path, objectives=[{"type": "narrate"}])
    build = make_blockout_build(tmp_path)
    assert adjudicate_on(gate, camp, build, row)["verdict"] == "UNBOUND"


def test_every_live_ledger_row_anchors_its_absence_in_the_source(gate):
    """The live data against the rule, with the count COMPUTED from the ledger.
    A row that measured both sides in the build tree could never reach
    INAPPLICABLE — it would refuse forever — so this states, rather than
    assumes, that the guard above binds to nothing today."""
    doc = gate.load_ledger(gate.DEFAULT_LEDGER)
    rows = [r for r in doc["findings"] if r.get("binding")]
    assert rows, "the ledger declares no binding probes at all"
    build_side_only = [
        r["id"]
        for r in rows
        if not gate._absence_is_declared(r["binding"], r.get("applies_when"))
    ]
    assert build_side_only == [], build_side_only


# ---------------------------------------------------------------------------
# The design gate (spec-0061): a build that carries a design record is held to
# it before it is staged
# ---------------------------------------------------------------------------
#
# A `drill3-01`-shaped row, driven from fixtures in all three directions: a `dw`
# carrier, a count of rows in a derived artifact, and a precondition measured
# over the campaign SOURCE. The fixture row's precondition is `world.json`, so
# every campaign is a member of its class and its zero is always `UNBOUND`; the
# LIVE rows, whose class is the record a campaign carries, are driven in the
# block below.

DESIGN_ROW = {
    "id": "drill3-01-like",
    "finding": "a night delve was built, rendered and reviewed under noon daylight",
    "carrier": {"kind": "dw", "code": "DW0890"},
    "binding": {"kind": "artifact", "file": "design-record.json", "path": "references"},
    "applies_when": {"kind": "campaign", "glob": "world.json"},
}


def design_subject(gate, tmp_path, *, references, record=True, unparseable=False):
    """A campaign with a `world.json` and a build whose design ledger says
    `references`. `record=False` omits the ledger entirely — the *I could not
    look* state, which is a different fact from a ledger reporting zero."""
    camp = make_campaign(tmp_path, objectives=[{"type": "interact"}])
    (camp / "world.json").write_text(json.dumps({"content": {"time": "night"}}))
    build = make_build(tmp_path)
    path = build / "validation" / "design-record.json"
    if unparseable:
        path.write_text("{ this is not JSON")
    elif record:
        path.write_text(
            json.dumps({"references": references, "image_files": references})
        )
    return gate.Subject(camp, build)


def test_zero_rows_over_a_class_the_campaign_carries_is_refused(gate, tmp_path):
    """Zero rows in the build's record while the row's precondition counts a
    member of the class on this campaign: nothing binds to an object that is
    there, so the gate refuses rather than calling the zero a design choice."""
    subj = design_subject(gate, tmp_path, references=0)
    r = gate.adjudicate(DESIGN_ROW, engine_of(gate), subj)
    assert r["verdict"] == "UNBOUND", r
    assert r["binding"] == 0
    assert r["precondition"] == 1, "every campaign is a member of the class"


def test_one_approved_reference_image_binds_the_design_gate(gate, tmp_path):
    subj = design_subject(gate, tmp_path, references=1)
    r = gate.adjudicate(DESIGN_ROW, engine_of(gate), subj)
    assert r["verdict"] == "BOUND", r
    assert r["binding"] == 1


def test_a_design_record_the_gate_cannot_parse_is_missing_check(gate, tmp_path):
    """Format rot, not a design finding: the gate says it could not read the
    document rather than reporting a zero it never measured."""
    subj = design_subject(gate, tmp_path, references=0, unparseable=True)
    r = gate.adjudicate(DESIGN_ROW, engine_of(gate), subj)
    assert r["verdict"] == "MISSING-CHECK", r


def test_a_build_that_wrote_no_design_record_is_missing_check(gate, tmp_path):
    """The ledger is written by every build, so its absence is the engine
    failing to look — never a campaign with no approved design."""
    subj = design_subject(gate, tmp_path, references=0, record=False)
    r = gate.adjudicate(DESIGN_ROW, engine_of(gate), subj)
    assert r["verdict"] == "MISSING-CHECK", r


# ---------------------------------------------------------------------------
# `drill3-03`: a build the owner walks answers every approved picture with a
# view of the built world, or is not staged (spec-0070)
# ---------------------------------------------------------------------------
#
# The same shape one key over. It is the ledger's `answered`, and the state it
# exists to refuse is the one the BUILD cannot: a campaign with approved
# pictures and no `design/cameras.json` at all, which builds green because the
# first build of every campaign is the build its cameras are written against.

ANSWERED_ROW = {
    "id": "drill3-03-like",
    "finding": "no rendered view of the built world answered any approved picture",
    "carrier": {"kind": "dw", "code": "DW0900"},
    "binding": {"kind": "artifact", "file": "design-record.json", "path": "answered"},
    "applies_when": {"kind": "campaign", "glob": "world.json"},
}


def answered_subject(gate, tmp_path, *, references, answered, key=True):
    """A campaign whose build ledger records `references` rows and `answered`
    of them with a camera. `key=False` writes the ledger WITHOUT `answered` —
    an older build, or an engine that stopped counting, which is *I could not
    look* and never a zero."""
    camp = make_campaign(tmp_path, objectives=[{"type": "interact"}])
    (camp / "world.json").write_text(json.dumps({"content": {"time": "night"}}))
    build = make_build(tmp_path)
    doc = {"references": references, "image_files": references, "cameras": answered}
    if key:
        doc["answered"] = answered
    (build / "validation" / "design-record.json").write_text(json.dumps(doc))
    return gate.Subject(camp, build)


def test_approved_pictures_with_no_camera_are_refused_at_staging(gate, tmp_path):
    """Six approved pictures, no camera record: the build was green and the
    walk is refused. This is the half of the rule the build deliberately does
    not hold."""
    subj = answered_subject(gate, tmp_path, references=6, answered=0)
    r = gate.adjudicate(ANSWERED_ROW, engine_of(gate), subj)
    assert r["verdict"] == "UNBOUND", r
    assert r["binding"] == 0
    assert r["precondition"] == 1, "every campaign is a member of the class"


def test_every_approved_picture_answered_binds_the_row(gate, tmp_path):
    subj = answered_subject(gate, tmp_path, references=6, answered=6)
    r = gate.adjudicate(ANSWERED_ROW, engine_of(gate), subj)
    assert r["verdict"] == "BOUND", r
    assert r["binding"] == 6


def test_a_ledger_with_no_answered_key_is_missing_check(gate, tmp_path):
    """An engine that stopped writing the count is format rot, not a campaign
    that answered nothing."""
    subj = answered_subject(gate, tmp_path, references=6, answered=6, key=False)
    r = gate.adjudicate(ANSWERED_ROW, engine_of(gate), subj)
    assert r["verdict"] == "MISSING-CHECK", r


def test_the_design_record_is_a_stage_document_the_gate_holds(gate):
    """Without this the gate has no parsed copy of a document the compiler
    reads, and a campaign carrying one reds `MISSING-CHECK` as format rot."""
    assert "design.json" in gate.Subject.STAGE_FILES


# ---------------------------------------------------------------------------
# A test level: the object determines the kind
# ---------------------------------------------------------------------------
#
# A test level carries no design record (spec-0122 §7.2), and neither does any
# campaign that approved its design with no reference picture: the pictures are
# an optional step. The LIVE `drill3-01` / `drill3-03` rows are driven here, not
# copies, because copies kept passing while the live rows' class was keyed to
# something else. What moves is only which parts of a design record the
# campaign carries — `design.json`, the approved set `design/README.md` names —
# and what its build carries.

LIVE_DESIGN_ROWS = ("drill3-01", "drill3-03")


def live_row(rid):
    doc = json.loads((REPO_ROOT / "docs" / "playtest-findings.json").read_text())
    rows = [r for r in doc["findings"] if r["id"] == rid]
    assert len(rows) == 1, rid
    return rows[0]


def tl_tree(
    root, name, *, declared, carried, design_dir=False, readme=False, references=None, answered=0
):
    """`(campaign, build)`: a campaign called `name`, by default with no design
    record at all. `declared` is what its `world.json` says (`True`, `False`, or
    `None` for no field); `carried` is the build manifest's `test_level` (`None`
    for no key). `readme` writes the approved set's `design/README.md`;
    `references` (a count, `0` for an empty list) writes `design.json` with that many rows and
    a build record counting them; `answered` is how many a camera answers."""
    camp = root / name
    camp.mkdir(parents=True, exist_ok=True)
    content = {"title": "t", "theme": "t", "premise": "p", "seed": 1, "target_minutes": 10}
    if declared is not None:
        content["test_level"] = declared
    (camp / "world.json").write_text(json.dumps({"stage": "world", "content": content}))
    if design_dir:
        (camp / "design").mkdir(exist_ok=True)
        (camp / "design" / "build_pieces.py").write_text("print('a piece')\n")
    if readme:
        (camp / "design").mkdir(exist_ok=True)
        (camp / "design" / "README.md").write_text("# approved design\n\n| `concept/a` |\n")
    inputs = {"world.json": "0" * 8}
    if references is not None:
        refs = [
            {"name": f"concept/r{i}", "shows": "s", "time": "noon", "weather": "clear"}
            for i in range(references)
        ]
        (camp / "design.json").write_text(
            json.dumps({"stage": "design", "content": {"references": refs}})
        )
        inputs["design.json"] = "1" * 8
    build = root / f"{name}.out"
    (build / "validation").mkdir(parents=True, exist_ok=True)
    fields = {"inputs": inputs}
    if carried is not None:
        fields["test_level"] = carried
    (build / "manifest.json").write_text(manifest(**fields))
    n = references or 0
    (build / "validation" / "design-record.json").write_text(
        json.dumps({"references": n, "image_files": n, "cameras": answered, "answered": answered})
    )
    return camp, build


def tl_subject(gate, root, name, **kw):
    return gate.Subject(*tl_tree(root, name, **kw))


@pytest.mark.parametrize("rid", LIVE_DESIGN_ROWS)
@pytest.mark.parametrize("design_dir", [False, True])
@pytest.mark.parametrize("declared", [None, False])
def test_a_campaign_that_approved_no_reference_picture_measures_the_design_class_zero(
    gate, tmp_path, rid, design_dir, declared
):
    """No `design.json`, no approved set named in `design/README.md`: the
    reference pictures are an optional step, and a campaign that took none is a
    declared zero — counted, never refused — whether or not something else (a
    build script) sits under `design/`, and whether or not it is a test level."""
    subj = tl_subject(
        gate, tmp_path, "c", declared=declared, carried=None, design_dir=design_dir
    )
    r = gate.adjudicate(live_row(rid), engine_of(gate), subj)
    assert r["verdict"] == "INAPPLICABLE", r
    assert r["binding"] == 0 and r["precondition"] == 0, r


@pytest.mark.parametrize("rid", LIVE_DESIGN_ROWS)
def test_a_declared_test_level_measures_the_design_class_zero(gate, tmp_path, rid):
    subj = tl_subject(gate, tmp_path, "c", declared=True, carried=True, design_dir=True)
    r = gate.adjudicate(live_row(rid), engine_of(gate), subj)
    assert r["verdict"] == "INAPPLICABLE", r
    assert r["precondition"] == 0, r


def test_an_approved_set_with_its_record_lost_is_refused(gate, tmp_path):
    """`design/README.md` names an approved set and `design.json` is gone: a
    record lost, never a campaign that chose no pictures. The README is written
    by the same step that writes the record, so a lost `design.json` cannot
    supply the absence of both."""
    subj = tl_subject(gate, tmp_path, "c", declared=None, carried=None, readme=True)
    r = gate.adjudicate(live_row("drill3-01"), engine_of(gate), subj)
    assert r["verdict"] == "UNBOUND", r
    assert r["binding"] == 0 and r["precondition"] == 1, r


def test_a_present_record_with_an_unanswered_picture_is_refused(gate, tmp_path):
    """A present record is held whole: three approved pictures and no camera
    answering any of them refuses `drill3-03`, while `drill3-01` binds the rows."""
    subj = tl_subject(gate, tmp_path, "c", declared=None, carried=None, readme=True, references=3)
    r = gate.adjudicate(live_row("drill3-03"), engine_of(gate), subj)
    assert r["verdict"] == "UNBOUND", r
    assert r["binding"] == 0 and r["precondition"] == 1, r
    r = gate.adjudicate(live_row("drill3-01"), engine_of(gate), subj)
    assert r["verdict"] == "BOUND" and r["binding"] == 3, r


def test_a_present_but_empty_record_is_refused(gate, tmp_path):
    """`design.json` with no row is not how a campaign says it took no pictures
    (that campaign carries no `design.json`): present, it is judged, and the
    zero it states is a red."""
    subj = tl_subject(gate, tmp_path, "c", declared=None, carried=None, references=0)
    r = gate.adjudicate(live_row("drill3-03"), engine_of(gate), subj)
    assert r["verdict"] == "UNBOUND", r


@pytest.mark.parametrize("rid", LIVE_DESIGN_ROWS)
def test_a_present_record_answered_whole_binds(gate, tmp_path, rid):
    subj = tl_subject(
        gate, tmp_path, "c", declared=None, carried=None, readme=True, references=3, answered=3
    )
    r = gate.adjudicate(live_row(rid), engine_of(gate), subj)
    assert r["verdict"] == "BOUND" and r["binding"] == 3, r


@pytest.mark.parametrize(
    "declared,carried,needle",
    [
        (True, None, "was not compiled from one"),
        (True, False, "was not compiled from one"),
        (None, True, "does not declare"),
    ],
)
def test_a_build_and_a_source_that_disagree_about_the_declaration_are_refused(
    gate, tmp_path, declared, carried, needle
):
    subj = tl_subject(gate, tmp_path, "the-thing", declared=declared, carried=carried)
    why = gate.test_level_refusal(subj)
    assert why is not None and needle in why, why


def test_a_campaign_declaring_nothing_is_not_refused(gate, tmp_path):
    subj = tl_subject(gate, tmp_path, "c", declared=None, carried=None)
    assert gate.test_level_refusal(subj) is None


def test_the_gate_reads_no_demo_queue():
    """The engine's demo queue is the engine repository's own concern
    (`tools/ci/check-demo-queue.py`): the creator's gate neither reads it nor
    carries a verdict about it."""
    src = SCRIPT.read_text()
    for gone in ("DEMO-UNQUEUED", "demo_refusal", "demo-levels.md", "demo_queue"):
        assert gone not in src, gone


def tl_cli(tmp_path, name, *, declared, carried, rows, extra=(), **design):
    """The real gate end to end."""
    root = tmp_path / "cli"
    root.mkdir(parents=True, exist_ok=True)
    camp, tree = tl_tree(root, name, declared=declared, carried=carried, **design)
    ledger = root / "led.json"
    ledger.write_text(json.dumps({"findings": rows}))
    proc = subprocess.run(
        [sys.executable, str(SCRIPT), "--campaign", str(camp), "--build", str(tree),
         *proofs(tree), "--ledger", str(ledger), *extra],
        capture_output=True, text=True,
    )
    return proc, tree


REASON = "a reason that is long enough to be one"


def test_a_declared_test_level_with_no_record_stages_with_the_design_rows_at_zero(tmp_path):
    """A test level, declared and carried, with no design record: both live
    design-record rows measure zero and the token says so."""
    proc, tree = tl_cli(
        tmp_path, "a-test", declared=True, carried=True,
        rows=[live_row(r) for r in LIVE_DESIGN_ROWS],
    )
    assert proc.returncode == 0, proc.stdout + proc.stderr
    assert "is a declared test level" in proc.stderr
    token = json.loads((tree / "staging-admission.json").read_text())
    assert sorted(token["inapplicable"]) == sorted(LIVE_DESIGN_ROWS)


def test_a_build_not_of_its_source_is_refused_unless_overridden(tmp_path):
    """Declared in the source, not carried by the build: the build is not of
    this source, refused before any row is read; `--stage-anyway` admits it
    and names the refusal."""
    proc, tree = tl_cli(
        tmp_path / "plain", "a-test", declared=True, carried=False,
        rows=[live_row(r) for r in LIVE_DESIGN_ROWS],
    )
    assert proc.returncode == 1, proc.stdout + proc.stderr
    assert "the build is not of this source" in proc.stderr
    assert not (tree / "staging-admission.json").exists()
    proc, tree = tl_cli(
        tmp_path / "anyway", "a-test", declared=True, carried=False,
        rows=[live_row(r) for r in LIVE_DESIGN_ROWS], extra=("--stage-anyway", REASON),
    )
    assert proc.returncode == 0, proc.stdout + proc.stderr
    assert "OVERRODE not stageable" in proc.stderr
    assert (tree / "staging-admission.json").is_file()


def test_a_campaign_with_no_reference_pictures_stages_end_to_end(tmp_path):
    """No declaration and no design record: the pictures are optional, so the
    campaign stages, and the two design rows are stated as zeros — in the
    report's INAPPLICABLE section and in the token — never refused."""
    proc, tree = tl_cli(
        tmp_path, "no-pictures", declared=None, carried=None,
        rows=[live_row(r) for r in LIVE_DESIGN_ROWS],
    )
    assert proc.returncode == 0, proc.stdout + proc.stderr
    token = json.loads((tree / "staging-admission.json").read_text())
    assert sorted(token["inapplicable"]) == sorted(LIVE_DESIGN_ROWS)
    assert "validation/design-record.json:references = 0" in proc.stdout, proc.stdout
    assert "validation/design-record.json:answered = 0" in proc.stdout, proc.stdout
    assert "2 of 2 finding class(es) are INAPPLICABLE" in proc.stderr, proc.stderr


def test_a_campaign_whose_record_is_partial_is_refused_end_to_end(tmp_path):
    """The other direction: the approved set is named and its record is gone,
    or the record is present and a picture is unanswered — refused, no token."""
    for case, design in (("lost", {"readme": True}), ("unanswered", {"references": 2})):
        proc, tree = tl_cli(
            tmp_path / case, "a-delve", declared=None, carried=None,
            rows=[live_row(r) for r in LIVE_DESIGN_ROWS], **design,
        )
        assert proc.returncode == 1, (case, proc.stdout + proc.stderr)
        assert "UNBOUND" in proc.stderr, (case, proc.stderr)
        assert not (tree / "staging-admission.json").exists(), case


# ---------------------------------------------------------------------------
# An instrument does not write into what it measures
#
# The report names every ledger row, so it prints the strings the ledger's own
# probes search the build tree for. Written INSIDE `--build` — which is what
# the staging surface did — it became, from the second run onward, a file that
# satisfied the probe it was describing, and the red count moved by one between
# the run that prints `N` and the run handed `--acknowledge-red N`. The
# anti-habit guard on the override then refused every time the documented
# sequence was followed.
#
# The guard is CORRECT and is not touched here — the last test in this block
# drives it and requires it to keep refusing. What is repaired is the write.
# ---------------------------------------------------------------------------


# A row whose probe reads the BUILD TREE for a string the gate's own report
# prints while describing the row. `bell-12` is exactly this shape over
# `minecraft:mannequin`; the needle here is this row's own id, which the report
# prints in the per-finding table, so the fixture reproduces the mechanism
# without depending on today's ledger.
SELF_HIT_ROW = {
    "id": "selfhit",
    "finding": "a probe that reads the build tree for a string this report prints",
    "carrier": {"kind": "dw", "code": LIVE_CODE},
    "binding": {"kind": "out", "glob": "**", "contains": "selfhit"},
}


def test_a_report_written_inside_the_build_tree_is_refused(gate, tmp_path):
    """The entry-point refusal: the error is refused where it is entered."""
    # `gate_cli` builds the fixture; the path the report must NOT take is only
    # knowable once the tree exists, so the refusal is driven by a second run.
    _, tree = gate_cli(
        tmp_path, "inside", [{"type": "narrate"}], [dict(BOUND_ROW, id="ok")]
    )
    proc = subprocess.run(
        [
            sys.executable, str(SCRIPT),
            "--campaign", str(tmp_path / "inside" / "camp"),
            "--build", str(tree), *proofs(tree),
            "--ledger", str(tmp_path / "inside" / "led.json"),
            "--report", str(tree / "staging-gate.md"),
        ],
        capture_output=True, text=True,
    )
    assert proc.returncode == 2, proc.stdout + proc.stderr
    assert "INSIDE the build tree this gate measures" in proc.stderr
    assert not (tree / "staging-gate.md").exists(), "and it wrote nothing"
    # The refusal names where to put it instead, so it is actionable.
    assert ".gate/" in proc.stderr


def test_a_json_verdict_file_inside_the_build_tree_is_refused_too(gate, tmp_path):
    _, tree = gate_cli(
        tmp_path, "jsoninside", [{"type": "narrate"}], [dict(BOUND_ROW, id="ok")]
    )
    proc = subprocess.run(
        [
            sys.executable, str(SCRIPT),
            "--campaign", str(tmp_path / "jsoninside" / "camp"),
            "--build", str(tree), *proofs(tree),
            "--ledger", str(tmp_path / "jsoninside" / "led.json"),
            "--json", str(tree / "verdicts.json"),
        ],
        capture_output=True, text=True,
    )
    assert proc.returncode == 2, proc.stdout + proc.stderr
    assert "--json" in proc.stderr
    assert not (tree / "verdicts.json").exists()


def test_the_admission_token_may_live_there_and_only_under_its_one_name(gate, tmp_path):
    """The token has to be inside the tree — `validation/staging-admission.sh`
    reads it out of the served tree — so it is the one exception, at one name.
    A token under any other name inside the tree is refused: a name the
    exclusion does not know is a file the next run counts."""
    proc, tree = gate_cli(tmp_path, "admit", [{"type": "narrate"}], [dict(BOUND_ROW, id="ok")])
    assert proc.returncode == 0, proc.stderr
    assert (tree / "staging-admission.json").is_file(), "the default lands, unrefused"

    proc = subprocess.run(
        [
            sys.executable, str(SCRIPT),
            "--campaign", str(tmp_path / "admit" / "camp"),
            "--build", str(tree), *proofs(tree),
            "--ledger", str(tmp_path / "admit" / "led.json"),
            "--admit", str(tree / "elsewhere.json"),
        ],
        capture_output=True, text=True,
    )
    assert proc.returncode == 2, proc.stdout + proc.stderr
    assert "--admit" in proc.stderr
    assert not (tree / "elsewhere.json").exists()


def test_the_gates_own_token_is_not_counted_as_evidence_about_the_build(gate, tmp_path):
    """The artifact that has to live inside the measured tree.

    The token names the reds, so it carries the needle of any row whose probe
    globs the tree for a finding id. Counted, the row would report 1 and the red
    list would move between two runs of an unchanged campaign.
    """
    camp = make_campaign(tmp_path, objectives=[{"type": "narrate"}])
    build = make_build(tmp_path)
    (build / "staging-admission.json").write_text(
        json.dumps({gate.GATE_ARTIFACT_KEY: True, "reds": ["selfhit"]})
    )
    subj = gate.Subject(camp, build)
    r = gate.adjudicate(SELF_HIT_ROW, engine_of(gate), subj)
    assert r["binding"] == 0, r
    assert "1 gate artifact(s) excluded" in r["detail"], r["detail"]


def test_a_report_planted_in_the_tree_by_hand_is_skipped_too(gate, tmp_path):
    """The perturbation the brief names: plant the report inside the tree and
    check the count does not move.

    A report has no business in a build tree and the flag now refuses to put one
    there — but a copy is one `cp` away, and a rule keyed to the token's NAME
    would skip the artifact that was never the problem while counting the one
    that was. The marker is on the bytes, so the name is irrelevant.
    """
    camp = make_campaign(tmp_path, objectives=[{"type": "narrate"}])
    build = make_build(tmp_path)
    subj = gate.Subject(camp, build)
    clean = gate.adjudicate(SELF_HIT_ROW, engine_of(gate), subj)
    assert clean["binding"] == 0, clean

    (build / "whatever-someone-called-it.md").write_text(
        gate.render_report({"ledger_version": "x"}, subj, [clean], False)
    )
    planted = gate.adjudicate(SELF_HIT_ROW, engine_of(gate), gate.Subject(camp, build))
    assert planted["binding"] == 0, (
        "the count does not move when the gate's own report is in the tree: "
        + str(planted)
    )
    assert "1 gate artifact(s) excluded" in planted["detail"]


def test_and_the_same_report_with_its_marker_stripped_is_counted(gate, tmp_path):
    """The other direction, so the test above is not measuring a dead probe.

    The same bytes minus the one line that says whose file this is are an
    ordinary file in a build tree, and an ordinary file in a build tree is
    evidence.
    """
    camp = make_campaign(tmp_path, objectives=[{"type": "narrate"}])
    build = make_build(tmp_path)
    subj = gate.Subject(camp, build)
    report = gate.render_report(
        {"ledger_version": "x"},
        subj,
        [gate.adjudicate(SELF_HIT_ROW, engine_of(gate), subj)],
        False,
    )
    stripped = "\n".join(
        ln for ln in report.split("\n") if gate.GATE_ARTIFACT_MARKER not in ln
    )
    assert gate.GATE_ARTIFACT_MARKER not in stripped
    (build / "whatever-someone-called-it.md").write_text(stripped)
    r = gate.adjudicate(SELF_HIT_ROW, engine_of(gate), gate.Subject(camp, build))
    assert r["binding"] == 1, r


def test_the_red_count_does_not_move_between_two_runs_of_one_tree(gate, tmp_path):
    """The whole defect, end to end, over the real CLI.

    Two runs, one unchanged campaign and one unchanged build tree, with the
    self-hitting row live. Before the repair the second run counted the first
    run's report and reported one more red. The counts must be equal, and the
    second run's `--acknowledge-red` must be admitted by the number the first
    run printed.
    """
    root = tmp_path / "twice"
    root.mkdir()
    camp = make_campaign(root, objectives=[{"type": "narrate"}])
    tree = make_build(root)
    (tree / "manifest.json").write_text(manifest(inputs={"quests.json": "0" * 8}))
    ledger = root / "led.json"
    ledger.write_text(json.dumps({"findings": [dict(SELF_HIT_ROW)]}))
    report = root / "out.gate" / "staging-gate.md"

    def once(*extra):
        return subprocess.run(
            [
                sys.executable, str(SCRIPT),
                "--campaign", str(camp), "--build", str(tree), *proofs(tree),
                "--ledger", str(ledger), "--report", str(report), *extra,
            ],
            capture_output=True, text=True,
        )

    first = once()
    assert first.returncode == 1, first.stderr
    assert "--acknowledge-red 1" in first.stderr
    assert report.is_file(), "the report landed — beside the tree, not inside it"
    assert "0 gate artifact(s) excluded" in report.read_text(), (
        "and nothing of the gate's was in the tree to skip on the first run"
    )

    second = once()
    assert second.returncode == 1, second.stderr
    assert "--acknowledge-red 1" in second.stderr, (
        "the count did not move between two runs of one tree: " + second.stderr
    )

    # The prescribed sequence completes: read N, run again with N. This one
    # mints a token, INSIDE the tree, whose `reds` list names the very row
    # whose probe globs the tree for that string.
    third = once("--stage-anyway", "a deliberate look at one beat, not a QC round",
                 "--acknowledge-red", "1")
    assert third.returncode == 0, third.stdout + third.stderr
    token = tree / "staging-admission.json"
    assert "selfhit" in token.read_text(), (
        "the fixture only means something if the token really carries the needle"
    )

    # And a run after that token exists reports the same list. Counted, the row
    # would go BOUND, the red list would empty, and the same --acknowledge-red
    # the page just told the creator to type would be refused for overriding
    # nothing.
    fourth = once()
    assert fourth.returncode == 1, fourth.stdout + fourth.stderr
    assert "--acknowledge-red 1" in fourth.stderr
    assert "1 gate artifact(s) excluded" in report.read_text()


def test_the_stale_count_guard_still_refuses(gate, tmp_path):
    """The half that is CORRECT and may not be weakened. An acknowledged count
    that does not match the list is refused, and the refusal says the number
    moved. Nothing above may make this pass."""
    root = tmp_path / "guard"
    root.mkdir()
    camp = make_campaign(root, objectives=[{"type": "narrate"}])
    tree = make_build(root)
    (tree / "manifest.json").write_text(manifest(inputs={"quests.json": "0" * 8}))
    ledger = root / "led.json"
    ledger.write_text(json.dumps({"findings": [
        {"id": "a", "finding": "uncovered", "carrier": None},
        {"id": "b", "finding": "uncovered", "carrier": None},
    ]}))
    proc = subprocess.run(
        [
            sys.executable, str(SCRIPT), "--campaign", str(camp), "--build", str(tree), *proofs(tree),
            "--ledger", str(ledger),
            "--stage-anyway", "a deliberate look at one beat, not a QC round",
            "--acknowledge-red", "1",
        ],
        capture_output=True, text=True,
    )
    assert proc.returncode == 2, proc.stdout + proc.stderr
    assert "does not match the 2 red finding(s)" in proc.stderr
    assert "The number moved since you last looked" in proc.stderr
    assert not (tree / "staging-admission.json").exists()


def test_the_staging_surface_writes_its_report_outside_the_tree(gate):
    """The invocation, not a doc line. `playtest-server.sh` is the caller that
    put the report inside the tree; if it goes back, this reds."""
    root = pathlib.Path(__file__).resolve().parents[2]
    server = (root / "tools" / "lib" / "playtest-image.sh").read_text()
    assert '--report "$GATE_REPORT"' in server
    assert 'GATE_DIR="${OUT_DIR%/}.gate"' in server
    assert '"$OUT_DIR/staging-gate.md"' not in server, (
        "the report is a sibling of the build tree, never a child of it"
    )


# ---------------------------------------------------------------------------
# The machine proofs: no token without a green critical path and a world that
# is the engine's model, both for THIS build. The Treehouse Camp was admitted
# with its bot red and 6,607 `structure_void` blocks in its server save.
# ---------------------------------------------------------------------------


def _proof_subject(tmp_path, *, red_ledger=False):
    tree = tmp_path / "out"
    (tree / "validation").mkdir(parents=True, exist_ok=True)
    (tree / "manifest.json").write_text(manifest(outputs={"a": "b"}))
    # The engine writes its record of premises in every build of the code set
    # of spec-0147, a build that states no play included.
    (tree / "validation" / "plays.json").write_text(json.dumps({"stated": 0, "plays": []}))
    camp = make_campaign(tmp_path, objectives=[{"type": "interact"}])
    ledger = tmp_path / "led.json"
    rows = [dict(BOUND_ROW, id="ok")]
    if red_ledger:
        rows.append({"id": "red", "finding": "an uncovered class", "carrier": None})
    ledger.write_text(json.dumps({"findings": rows}))
    base = [sys.executable, str(SCRIPT), "--campaign", str(camp), "--build", str(tree),
            "--ledger", str(ledger)]
    return tree, base


def _run_gate(cmd):
    return subprocess.run(cmd, capture_output=True, text=True)


def test_no_token_without_the_two_proof_records(gate, tmp_path):
    tree, base = _proof_subject(tmp_path)
    proc = _run_gate(base)
    assert proc.returncode == 1, proc.stderr
    assert "not proven completable" in proc.stderr
    assert "no bot ladder run report was presented" in proc.stderr
    assert "no written-world record was presented" in proc.stderr
    assert not (tree / "staging-admission.json").exists()
    assert verify(tree).returncode == 1


@pytest.mark.parametrize(
    "perturb, said",
    [
        ({"critical_path": False}, "stage `critical-path` is RED (1 failure(s)): step 4: No path to the goal!"),
        ({"world": False}, "7 cell(s) of 100 compared differ; first [30, 86, 48]: written minecraft:oak_planks / server minecraft:structure_void"),
        ({"other_build": True}, "is a run of another build"),
        ({"items": 347}, "0 cell(s) of 100 compared differ; 347 item entit(y/ies) lie in the save against 0 declared, first minecraft:gravel at [118.84, 66.0, 99.7]"),
        ({"objects": False}, "written world (DW1040): 1 placed object(s) differ in no class; first: entity minecraft:villager at [5, 65, 4]: Tags differ"),
        ({"objects": None}, "written world (DW1040): "),
    ],
)
def test_a_red_or_foreign_proof_refuses_and_the_override_lists_it(gate, tmp_path, perturb, said):
    tree, base = _proof_subject(tmp_path)
    proc = _run_gate(base + proofs(tree, **perturb))
    assert proc.returncode == 1, proc.stderr
    assert said in proc.stderr, proc.stderr
    assert not (tree / "staging-admission.json").exists()
    # The same proofs under the override: admitted, the refusal listed.
    tree, base = _proof_subject(tmp_path / "o", red_ledger=True)
    proc = _run_gate(base + proofs(tree, **perturb) + [
        "--stage-anyway", "a deliberate look at one beat, not a QC round",
    ])
    assert proc.returncode == 0, proc.stderr
    assert "OVERRODE not proven completable" in proc.stderr
    assert said in proc.stderr, proc.stderr
    token = json.loads((tree / "staging-admission.json").read_text())
    assert any(said in r for r in token["override"]["refusals"])


def test_an_unproven_build_is_admitted_only_under_the_override(gate, tmp_path):
    tree, base = _proof_subject(tmp_path)
    assert _run_gate(base).returncode == 1
    assert not (tree / "staging-admission.json").exists()
    proc = _run_gate(base + ["--stage-anyway", "a quick look before the ladder has run"])
    assert proc.returncode == 0, proc.stderr
    assert proc.stderr.count("OVERRODE not proven completable") == 2, proc.stderr
    token = json.loads((tree / "staging-admission.json").read_text())
    assert token["overridden"] is True
    assert len(token["override"]["refusals"]) == 2


def test_the_token_records_what_the_proofs_established(gate, tmp_path):
    tree, base = _proof_subject(tmp_path)
    proc = _run_gate(base + proofs(tree))
    assert proc.returncode == 0, proc.stderr
    token = json.loads((tree / "staging-admission.json").read_text())
    assert token["proven"]["stages"] == {"critical-path": True}
    assert token["proven"]["written_world"]["model"] == 0
    assert len(token["proven"]["run_report_sha256"]) == 64


def _branch_subject(tmp_path, worlds=("world/0", "world/1")):
    """A proof subject whose build plans story worlds, and a passing
    `branch-runs.json` for it, written beside the tree as `branch-runs.sh` merges it."""
    import hashlib as _h

    tree, base = _proof_subject(tmp_path)
    (tree / "validation" / "branch-plan.json").write_text(json.dumps({
        "version": 1, "campaign_id": "c", "branches_unrealized": [],
        "branches": [{"id": w, "chronicle": None, "endings": []} for w in worlds],
    }))
    sha = _h.sha256((tree / "manifest.json").read_bytes()).hexdigest()
    record = {"version": 1, "campaign_id": "c", "tier": "all", "branches": [
        {"branch": w, "ran": True, "passed": True, "reason": None, "manifest_sha256": sha}
        for w in worlds
    ]}
    return tree, base, record


def _write_branch_runs(tmp_path, record):
    path = tmp_path / "branch-runs.json"
    path.write_text(json.dumps(record))
    return ["--branch-runs", str(path)]


def test_a_build_that_plans_story_worlds_is_admitted_only_with_every_world_passed(gate, tmp_path):
    """The critical path walks one world. A build whose plan names several is
    admitted only on a record of every one walked to a pass on THIS build."""
    tree, base, record = _branch_subject(tmp_path)
    proc = _run_gate(base + proofs(tree))
    assert proc.returncode == 1, proc.stderr
    assert "no branch-runs record was presented (--branch-runs <path>)" in proc.stderr, proc.stderr
    assert "plans 2 story world(s) (world/0, world/1)" in proc.stderr
    assert not (tree / "staging-admission.json").exists()

    proc = _run_gate(base + proofs(tree) + _write_branch_runs(tmp_path, record))
    assert proc.returncode == 0, proc.stderr
    token = json.loads((tree / "staging-admission.json").read_text())
    assert token["proven"]["branch_runs"]["passed"] == 2
    assert token["proven"]["branch_runs"]["planned"] == 2


@pytest.mark.parametrize(
    "perturb, said",
    [
        (lambda r: r["branches"][0].update(passed=False), "branch runs: `world/0` is RED"),
        (lambda r: r["branches"][1].update(ran=False, passed=False, reason="not selected by this tier"),
         "branch runs: `world/1` did not run (not selected by this tier)"),
        (lambda r: r["branches"].pop(), "branch runs: `world/1` has no row in"),
        (lambda r: r["branches"][0].update(manifest_sha256="0" * 64), "branch runs: `world/0` ran on another build"),
        (lambda r: r["branches"][0].pop("manifest_sha256"), "branch runs: `world/0` ran on another build (manifest none"),
        (lambda r: r.update(campaign_id="other"), "is a run of `other`, this build is `c`"),
    ],
)
def test_a_red_or_foreign_branch_run_refuses(gate, tmp_path, perturb, said):
    tree, base, record = _branch_subject(tmp_path)
    perturb(record)
    proc = _run_gate(base + proofs(tree) + _write_branch_runs(tmp_path, record))
    assert proc.returncode == 1, proc.stderr
    assert said in proc.stderr, proc.stderr
    assert not (tree / "staging-admission.json").exists()


def test_an_unrealized_branch_refuses_whatever_the_record_says(gate, tmp_path):
    tree, base, record = _branch_subject(tmp_path)
    plan = json.loads((tree / "validation" / "branch-plan.json").read_text())
    plan["branches_unrealized"] = ["branch/lost"]
    (tree / "validation" / "branch-plan.json").write_text(json.dumps(plan))
    proc = _run_gate(base + proofs(tree) + _write_branch_runs(tmp_path, record))
    assert proc.returncode == 1, proc.stderr
    assert "`branch/lost` is declared and no story world realizes it" in proc.stderr


def test_a_build_with_no_story_worlds_owes_no_branch_runs(gate, tmp_path):
    tree, base = _proof_subject(tmp_path)
    (tree / "validation" / "branch-plan.json").write_text(json.dumps({
        "version": 1, "campaign_id": "c", "branches": [], "branches_unrealized": [],
    }))
    proc = _run_gate(base + proofs(tree))
    assert proc.returncode == 0, proc.stderr
    token = json.loads((tree / "staging-admission.json").read_text())
    assert "branch_runs" not in token["proven"]


def test_coverage_only_judges_the_ledger_and_mints_nothing(gate, tmp_path):
    tree, base = _proof_subject(tmp_path)
    proc = _run_gate(base + ["--coverage-only"])
    assert proc.returncode == 0, proc.stderr
    assert "coverage only: no admission token written" in proc.stderr
    assert not (tree / "staging-admission.json").exists()
    proc = _run_gate(base + ["--coverage-only", "--admit", str(tmp_path / "t.json")])
    assert proc.returncode == 2, proc.stderr
    assert not (tmp_path / "t.json").exists()


# ---------------------------------------------------------------------------
# `bell-08` binds the respawn points the proof examined, not the pairs it made
# ---------------------------------------------------------------------------


def respawn_ledger(*, examined, pairs, hostiles=()):
    return {
        "code": "DW0478",
        "examined": examined,
        "hostiles": list(hostiles),
        "pairs": pairs,
        "unbound": pairs == 0,
    }


def bell08_verdict(gate, tmp_path, *, declared, ledger):
    row = live_rows(gate, {"bell-08"})["bell-08"]
    camp = make_campaign(tmp_path, objectives=[{"type": "set-checkpoint"}] * declared)
    build = make_build(tmp_path, validation={"respawn-safety.json": ledger})
    return gate.adjudicate(row, engine_of(gate), gate.Subject(camp, build))


def test_respawn_points_with_no_hostile_force_are_examined_and_stage(gate, tmp_path):
    """Three respawn points, no hostile force: the proof covered all three and
    made no comparison because there is nothing to compare against. A declaration
    of zero forces is legitimate; the gate states the count and does not refuse."""
    v = bell08_verdict(
        gate, tmp_path, declared=3, ledger=respawn_ledger(examined=3, pairs=0)
    )
    assert v["verdict"] == "BOUND", v
    assert v["binding"] == 3
    assert "respawn-safety.json:examined = 3" in v["detail"]


def test_a_proof_that_covered_none_of_the_declared_points_stays_unbound(gate, tmp_path):
    """The campaign declares three respawn points and the proof examined none:
    the row's own population went unexamined. Planted by the artifact, which is
    the only thing a defect in the proof can write."""
    v = bell08_verdict(
        gate,
        tmp_path,
        declared=3,
        ledger=respawn_ledger(examined=0, pairs=0, hostiles=["wave/a"]),
    )
    assert v["verdict"] == "UNBOUND", v
    assert v["binding"] == 0
    assert v["precondition"] == 3


def test_the_examined_respawn_points_bind_whatever_the_pairs_are(gate, tmp_path):
    """The existing island shape: points and forces compared."""
    v = bell08_verdict(
        gate,
        tmp_path,
        declared=3,
        ledger=respawn_ledger(examined=3, pairs=8, hostiles=["a", "b"]),
    )
    assert (v["verdict"], v["binding"]) == ("BOUND", 3), v


def test_no_respawn_point_declared_is_inapplicable(gate, tmp_path):
    v = bell08_verdict(
        gate,
        tmp_path,
        declared=0,
        ledger=respawn_ledger(examined=0, pairs=0),
    )
    assert v["verdict"] == "INAPPLICABLE", v


def _world_campaign(tmp_path, horizon):
    d = tmp_path / "camp"
    d.mkdir(exist_ok=True)
    content = {"id": "x", "name": "n"}
    if horizon is not None:
        content["horizon"] = horizon
    (d / "world.json").write_text(
        json.dumps({"dsl_version": "0.10.0", "stage": 1, "content": content})
    )
    return d


def _horizon_binding_rows():
    ledger = json.loads((REPO_ROOT / "docs" / "playtest-findings.json").read_text())
    rows = [
        r
        for r in ledger["findings"]
        if "horizon" in ((r.get("binding") or {}).get("match") or {}).get("eq", {})
    ]
    assert rows, "no ledger row binds on horizon; this test would be vacuous"
    return rows


@pytest.mark.parametrize(
    "horizon, bound",
    [
        ("ocean", 1),
        ({"base": "ocean"}, 1),
        ("void", 0),
        ({"base": "void"}, 0),
        (None, 0),
    ],
)
def test_the_horizon_class_binds_in_both_spellings(gate, tmp_path, horizon, bound):
    # The horizon is the string shorthand or the object form of one variant; a
    # raw comparison read the object form as absent and called the class
    # inapplicable. Every ledger row that binds on a horizon is driven.
    camp = _world_campaign(tmp_path, horizon)
    build = make_build(tmp_path)
    subj = gate.Subject(camp, build)
    for row in _horizon_binding_rows():
        n, _ = gate.probe(row["binding"], subj)
        assert n == bound, (row["id"], horizon, n)


def look_cli(tmp_path, *, look, extra=()):
    """The real gate over a campaign whose build manifest does or does not carry
    `look_only` (`delvec build --look`)."""
    root = tmp_path / "cli"
    root.mkdir(parents=True, exist_ok=True)
    camp, tree = tl_tree(root, "a-look", declared=None, carried=None)
    doc = json.loads((tree / "manifest.json").read_text())
    if look:
        doc["look_only"] = True
    (tree / "manifest.json").write_text(json.dumps(doc, indent=2, sort_keys=True) + "\n")
    ledger = root / "led.json"
    ledger.write_text(json.dumps({"findings": [live_row(r) for r in LIVE_DESIGN_ROWS]}))
    proc = subprocess.run(
        [sys.executable, str(SCRIPT), "--campaign", str(camp), "--build", str(tree),
         *proofs(tree), "--ledger", str(ledger), *extra],
        capture_output=True, text=True,
    )
    return proc, tree


def test_a_look_build_is_refused_before_any_row(tmp_path):
    """`delvec build --look` ran no check: its manifest says `look_only`, and the
    gate refuses it by that name and writes no token."""
    proc, tree = look_cli(tmp_path, look=True)
    assert proc.returncode == 1, proc.stdout + proc.stderr
    assert "is a look build (`manifest.json` `look_only`)" in proc.stderr
    assert "REFUSED — not stageable" in proc.stderr
    assert len(proc.stderr.strip().splitlines()) == 1, proc.stderr
    assert not (tree / "staging-admission.json").exists()


def test_the_look_refusal_comes_before_anything_else_is_read(tmp_path):
    """First means first: a look tree beside a ledger that does not exist is
    refused as a look, not as an unreadable ledger (which exits 2), and a stale
    token the tree carries is removed."""
    proc, tree = look_cli(tmp_path, look=True)
    (tree / "staging-admission.json").write_text("{}\n")
    camp = tmp_path / "cli" / "a-look"
    gone = subprocess.run(
        [sys.executable, str(SCRIPT), "--campaign", str(camp), "--build", str(tree),
         "--ledger", str(tmp_path / "no-such-ledger.json")],
        capture_output=True, text=True,
    )
    assert gone.returncode == 1, gone.stdout + gone.stderr
    assert "is a look build" in gone.stderr
    assert not (tree / "staging-admission.json").exists()


def test_the_same_build_without_the_mark_is_admitted(tmp_path):
    """The perturbation the look refusal alone can catch: the same tree, the
    same ledger, the manifest without the one key — admitted. So the refusal
    above is the mark's, not the tree's."""
    proc, tree = look_cli(tmp_path, look=False)
    assert proc.returncode == 0, proc.stdout + proc.stderr
    assert "look build" not in proc.stderr
    assert (tree / "staging-admission.json").is_file()


def test_stage_anyway_overrides_a_look_build_and_prints_it(tmp_path):
    """`--stage-anyway` overrides every refusal, this one included, and names
    it: on the page and in the token."""
    proc, tree = look_cli(tmp_path, look=True, extra=("--stage-anyway", REASON))
    assert proc.returncode == 0, proc.stdout + proc.stderr
    assert "OVERRODE not stageable" in proc.stderr
    assert "is a look build" in proc.stderr
    assert sum("OVERRODE" in l and "look build" in l for l in proc.stderr.splitlines()) == 1, proc.stderr
    token = json.loads((tree / "staging-admission.json").read_text())
    assert any("is a look build" in r for r in token["override"]["refusals"]), token


def test_a_look_build_and_a_proven_one_never_share_an_inputs_key(tmp_path):
    """The playtest's kept-image key: a look build of the same inputs is another
    tree, so `look` is a component of the key and the two never answer for each
    other."""
    ROOT = SCRIPT.parents[2]
    lib = ROOT / "tools" / "lib" / "playtest-image.sh"
    camp = tmp_path / "camp"
    camp.mkdir()
    (camp / "world.json").write_text("{}\n")
    delvec = tmp_path / "delvec"
    delvec.write_text("#!/bin/sh\n")

    def key(kind):
        script = (
            f'. "{ROOT}/tools/lib/checksum.sh"; . "{lib}"; '
            f'dw_playtest_inputs_list "{delvec}" "{camp}" "" "" "{ROOT}" {kind}'
        )
        r = subprocess.run(["bash", "-c", script], capture_output=True, text=True)
        assert r.returncode == 0, r.stderr
        return r.stdout

    proven, look = key('""'), key("look")
    assert "build look" not in proven
    assert look == proven.replace("lang default\n", "lang default\nbuild look\n")


# ---------------------------------------------------------------------------
# spec-0151 §9-§11: the craft report, the proof ledger and `--cold`
# ---------------------------------------------------------------------------


def _seal(gate, row):
    row = {k: v for k, v in row.items() if k != "sha256"}
    row["sha256"] = gate._canonical_sha(row)
    return row


def cold_subject(
    gate,
    tmp_path,
    *,
    ledger="ran",
    craft=None,
    manifest_of_ledger=None,
    green_on=None,
):
    """A proven build beside its campaign, as `delvec build` leaves them.

    `ledger` is the proof ledger the build left: `"ran"` (3 checks, all run),
    `"kept"` (3 checks, 2 kept), `"empty"` (no check), `"absent"` (none written);
    `manifest_of_ledger` writes the ledger for another manifest. `craft` is the
    list of craft-report rows (`None` writes no report). `green_on` makes the
    build state one play whose trial ledger holds a green row measured on that
    manifest digest."""
    import hashlib as _h

    tree, base = _proof_subject(tmp_path)
    camp = pathlib.Path(base[base.index("--campaign") + 1])
    sha = _h.sha256((tree / "manifest.json").read_bytes()).hexdigest()
    out = camp / ".out"
    out.mkdir(parents=True, exist_ok=True)
    if ledger != "absent":
        checks, kept = {"ran": (3, 0), "kept": (3, 2), "empty": (0, 0)}[ledger]
        (out / "proof-ledger.json").write_text(json.dumps({
            "format": "delvewright-proof-ledger/1",
            "manifest_sha256": manifest_of_ledger or sha,
            "cold": kept == 0, "checks": checks, "ran": checks - kept, "kept": kept,
            "rows": [],
        }))
    if craft is not None:
        (tree / "validation" / "craft-report.json").write_text(json.dumps({
            "format": 1,
            "intents": [
                {"intent": "play-in-light", "declared": True},
                {"intent": "tasks-findable", "declared": True},
                {"intent": "voice-matches-cast", "declared": False},
            ],
            "reports": [{"code": "DW0001", "intent": i, "at": "x", "message": "m"} for i in craft],
        }))
    if green_on is not None:
        premise, key = "a1" * 32, "c3" * 32
        (tree / "validation" / "plays.json").write_text(json.dumps({
            "stated": 1,
            "plays": [{"id": "play/p", "premise": premise, "rests_on": [], "performances": [],
                       "steps": [], "sha256": "0" * 64}],
        }))
        (tree / "validation" / "trial-plan.json").write_text(json.dumps(
            {"stated": 1, "trials": [{"play": "play/p", "premise": premise, "key": key, "steps": []}]}
        ))
        (out / "trial-ledger.json").write_text(json.dumps({"rows": [_seal(gate, {
            "play": "play/p", "premise": premise, "key": key, "verdict": "green",
            "measured": {"manifest_sha256": sha if green_on == "this" else "9" * 64},
        })]}))
    return tree, base + proofs(tree, plays=False)


def test_a_craft_report_is_counted_by_intent_in_the_token_and_refuses_nothing(gate, tmp_path):
    tree, cmd = cold_subject(gate, tmp_path, craft=["play-in-light", "play-in-light", "none"])
    proc = _run_gate(cmd)
    assert proc.returncode == 0, proc.stderr
    craft = json.loads((tree / "staging-admission.json").read_text())["proven"]["craft"]
    assert craft["reports"] == 3
    assert craft["by_intent"] == {"none": 1, "play-in-light": 2}
    assert craft["declared"] == ["play-in-light", "tasks-findable"]
    assert len(craft["sha256"]) == 64


def test_a_build_with_no_craft_report_carries_null_and_says_why(gate, tmp_path):
    tree, cmd = cold_subject(gate, tmp_path, craft=None)
    proc = _run_gate(cmd)
    assert proc.returncode == 0, proc.stderr
    craft = json.loads((tree / "staging-admission.json").read_text())["proven"]["craft"]
    assert craft["reports"] is None and "absent" in craft["why"]


def test_the_token_records_checks_ran_and_kept(gate, tmp_path):
    tree, cmd = cold_subject(gate, tmp_path, ledger="kept")
    proc = _run_gate(cmd)
    assert proc.returncode == 0, proc.stderr
    checks = json.loads((tree / "staging-admission.json").read_text())["proven"]["checks"]
    assert (checks["checks"], checks["ran"], checks["kept"]) == (3, 1, 2)
    assert len(checks["ledger_sha256"]) == 64 and checks["why"] is None


def test_a_ledger_of_another_manifest_records_no_check_count(gate, tmp_path):
    tree, cmd = cold_subject(gate, tmp_path, ledger="ran", manifest_of_ledger="9" * 64)
    proc = _run_gate(cmd)
    assert proc.returncode == 0, proc.stderr
    checks = json.loads((tree / "staging-admission.json").read_text())["proven"]["checks"]
    assert checks["ran"] is None and checks["kept"] is None
    assert "another manifest" in checks["why"]


def test_cold_admits_a_ledger_that_shows_every_check_run(gate, tmp_path):
    tree, cmd = cold_subject(gate, tmp_path, ledger="ran")
    proc = _run_gate(cmd + ["--cold"])
    assert proc.returncode == 0, proc.stderr
    proven = json.loads((tree / "staging-admission.json").read_text())["proven"]
    assert proven["cold"] is True and proven["cold_measured"]["ledger_kept"] == 0


def test_cold_refuses_a_ledger_that_shows_a_kept_check(gate, tmp_path):
    tree, cmd = cold_subject(gate, tmp_path, ledger="kept")
    proc = _run_gate(cmd + ["--cold"])
    assert proc.returncode == 1, proc.stderr
    assert "cold: the proof ledger shows 2 of 3 check(s) kept" in proc.stderr
    assert not (tree / "staging-admission.json").exists()


def test_the_same_kept_ledger_is_admitted_without_cold(gate, tmp_path):
    """The perturbation only `--cold` can catch: the same tree and ledger,
    staged for a playtest."""
    tree, cmd = cold_subject(gate, tmp_path, ledger="kept")
    proc = _run_gate(cmd)
    assert proc.returncode == 0, proc.stderr
    assert "cold:" not in proc.stderr


@pytest.mark.parametrize(
    "perturb, said",
    [
        ({"ledger": "absent"}, "cold: .out/proof-ledger.json is absent"),
        ({"ledger": "empty"}, "cold: the proof ledger records zero checks"),
        ({"ledger": "ran", "manifest_of_ledger": "9" * 64}, "cold: .out/proof-ledger.json is the ledger of another manifest"),
    ],
)
def test_cold_refuses_an_absent_empty_or_foreign_ledger(gate, tmp_path, perturb, said):
    tree, cmd = cold_subject(gate, tmp_path, **perturb)
    proc = _run_gate(cmd + ["--cold"])
    assert proc.returncode == 1, proc.stderr
    assert said in proc.stderr, proc.stderr


def test_cold_refuses_a_premise_whose_green_row_was_measured_on_another_manifest(gate, tmp_path):
    tree, cmd = cold_subject(gate, tmp_path, ledger="ran", green_on="other")
    proc = _run_gate(cmd + ["--cold"])
    assert proc.returncode == 1, proc.stderr
    assert "cold: premise `play/p`: its green row was measured on manifest" in proc.stderr
    # Not cold: the key is the play's, and the premise is tried.
    tree2, cmd2 = cold_subject(gate, tmp_path / "n", ledger="ran", green_on="other")
    assert _run_gate(cmd2).returncode == 0


def test_cold_admits_a_premise_whose_green_row_was_measured_on_this_manifest(gate, tmp_path):
    tree, cmd = cold_subject(gate, tmp_path, ledger="ran", green_on="this")
    proc = _run_gate(cmd + ["--cold"])
    assert proc.returncode == 0, proc.stderr
    measured = json.loads((tree / "staging-admission.json").read_text())["proven"]["cold_measured"]
    assert (measured["green_rows_read"], measured["green_rows_on_another_manifest"]) == (1, 0)


def test_stage_anyway_overrides_cold_on_its_own_line_and_the_token_names_it(gate, tmp_path):
    tree, cmd = cold_subject(gate, tmp_path, ledger="kept")
    proc = _run_gate(cmd + ["--cold", "--stage-anyway", REASON])
    assert proc.returncode == 0, proc.stderr
    over = [l for l in proc.stderr.splitlines() if "OVERRODE" in l and "cold:" in l]
    assert len(over) == 1, proc.stderr
    token = json.loads((tree / "staging-admission.json").read_text())
    assert any("cold:" in r for r in token["override"]["refusals"])
