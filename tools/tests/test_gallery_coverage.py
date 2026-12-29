"""The gallery coverage gate: does it RED when it should? (spec-0039 §8.15)

A coverage gate that can only ever go green is the vacuity this spec exists to
close, so the gate owes a red→green demonstration of its own. Every test here
drives `gallery_units` over a synthetic schema rather than over the real export:
the question is whether the *machinery* fires, and pinning that to the live
surface would make these tests fail every time the DSL grows — which is the one
thing the gate is supposed to do quietly.

The reachability half — that the release pipeline and the staging surface cannot
name the gallery — lives in `test_gallery_not_shippable.py`.
"""

from __future__ import annotations

import importlib.util
import json
import pathlib
import sys

import pytest

REPO = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "tools" / "ci"))

from gallery_units import Binder, Enumerator  # noqa: E402


def _load_checker():
    spec = importlib.util.spec_from_file_location(
        "check_gallery_coverage", REPO / "tools" / "ci" / "check-gallery-coverage.py"
    )
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def _schema(extra_props: dict | None = None, extra_variants: list | None = None) -> dict:
    """A miniature stage export with one record type and one tagged union."""
    props = {"id": {"type": "string"}, "name": {"type": "string"}}
    props.update(extra_props or {})
    variants = [
        {
            "type": "object",
            "properties": {"kind": {"const": "open", "type": "string"}, "at": {"type": "string"}},
            "required": ["kind"],
        },
        {
            "type": "object",
            "properties": {"kind": {"const": "shut", "type": "string"}},
            "required": ["kind"],
        },
    ]
    variants += extra_variants or []
    return {
        "world": {
            "title": "Envelope_for_WorldContent",
            "type": "object",
            "properties": {"content": {"$ref": "#/$defs/WorldContent"}},
            "$defs": {
                "WorldContent": {"type": "object", "properties": props},
                "Verb": {"oneOf": variants},
            },
        }
    }


def _doc(content: dict) -> dict:
    return {"content": content}


def test_enumerates_properties_and_variants():
    units = Enumerator(_schema()).run()
    assert "WorldContent.id" in units
    assert "Verb::open" in units
    assert "Verb::open.at" in units
    # The tag is the variant, never also a property of it (edge semantics 2).
    assert "Verb::open.kind" not in units


def test_binding_is_schema_guided_not_grep():
    """A string that merely SPELLS a variant name binds nothing."""
    schema = _schema({"verb": {"$ref": "#/$defs/Verb"}})
    e = Enumerator(schema)
    e.run()
    b = Binder(e)
    # `name` happens to hold the text "open"; only the tagged position counts.
    b.walk(schema["world"], _doc({"id": "x", "name": "open"}), "t")
    assert "Verb::open" not in b.bound
    b2 = Binder(e)
    b2.walk(schema["world"], _doc({"verb": {"kind": "open", "at": "a"}}), "t")
    assert "Verb::open" in b2.bound
    assert "Verb::open.at" in b2.bound


def test_a_new_unit_with_no_binding_is_unaccounted():
    """The red→green pair: the schema gains a unit, the document does not."""
    grown = _schema({"horizon": {"type": "string"}})
    e = Enumerator(grown)
    units = e.run()
    assert "WorldContent.horizon" in units

    b = Binder(e)
    b.walk(grown["world"], _doc({"id": "x", "name": "n"}), "t")
    unaccounted = set(units) - set(b.bound)
    assert "WorldContent.horizon" in unaccounted, "a new unit nothing writes must be a finding"

    b2 = Binder(e)
    b2.walk(grown["world"], _doc({"id": "x", "name": "n", "horizon": "ocean"}), "t")
    assert "WorldContent.horizon" not in set(units) - set(b2.bound), (
        "writing the field must discharge it — otherwise the gate is unfixable"
    )


def test_untagged_union_still_binds():
    """`CastEntry` is one placement OR a list of them, with no discriminator.

    The real regression: descending an untagged union as if it were a record
    found no `properties` and bound NOTHING, silently, on a value the campaign
    really wrote.
    """
    schema = _schema({"cast": {"$ref": "#/$defs/Entry"}})
    schema["world"]["$defs"]["Entry"] = {
        "anyOf": [
            {"$ref": "#/$defs/Placement"},
            {"type": "array", "items": {"$ref": "#/$defs/Placement"}},
        ]
    }
    schema["world"]["$defs"]["Placement"] = {
        "type": "object",
        "properties": {"at": {"type": "string"}, "doing": {"type": "string"}},
    }
    e = Enumerator(schema)
    e.run()
    b = Binder(e)
    b.walk(schema["world"], _doc({"cast": {"at": "a", "doing": "d"}}), "t")
    assert "Placement.at" in b.bound
    assert "Placement.doing" in b.bound


def test_a_list_against_an_optional_one_or_list_union_binds():
    """An optional field that is one place OR a list of them (`where`).

    `Option<Where>` wraps the union in a second one, so the array branch is not
    among the field's own branches: a list written there bound nothing, and the
    key only the list form uses read as unbound on a gallery that writes it.
    """
    schema = _schema({"where": {"anyOf": [{"$ref": "#/$defs/Where"}, {"type": "null"}]}})
    schema["world"]["$defs"]["Where"] = {
        "anyOf": [
            {"$ref": "#/$defs/Place"},
            {"type": "array", "items": {"$ref": "#/$defs/Place"}},
        ]
    }
    schema["world"]["$defs"]["Place"] = {
        "type": "object",
        "properties": {"anchor": {"type": "string"}, "gate": {"type": "string"}},
        "required": ["anchor"],
    }
    e = Enumerator(schema)
    units = e.run()
    for written, bound in [
        ({"anchor": "a"}, {"Place.anchor"}),
        ([{"anchor": "a", "gate": "g"}, {"anchor": "b"}], {"Place.anchor", "Place.gate"}),
    ]:
        b = Binder(e)
        b.walk(schema["world"], _doc({"where": written}), "t")
        assert {u for u in b.bound if u.startswith("Place.")} == bound
        assert not (set(b.bound) - set(units)), "every recorded id must be a real unit"


def test_untagged_record_union_picks_the_branch_that_fits():
    """`MobDrop` is `SlotDrop{slot}` or `ItemDrop{item, name}` — two records.

    The JSON type discriminates nothing here, so picking the first record branch
    bound `SlotDrop.slot` for every drop in the campaign and left the whole
    `ItemDrop` surface reading as unbound — on a gallery that writes both.
    Silent, and wrong in the direction that hides work.
    """
    schema = _schema({"drops": {"type": "array", "items": {"$ref": "#/$defs/Drop"}}})
    defs = schema["world"]["$defs"]
    defs["Drop"] = {"anyOf": [{"$ref": "#/$defs/SlotDrop"}, {"$ref": "#/$defs/ItemDrop"}]}
    defs["SlotDrop"] = {
        "type": "object",
        "properties": {"slot": {"type": "string"}},
        "required": ["slot"],
    }
    defs["ItemDrop"] = {
        "type": "object",
        "properties": {"item": {"type": "string"}, "name": {"type": "string"}},
        "required": ["item"],
    }
    e = Enumerator(schema)
    units = e.run()
    b = Binder(e)
    doc = _doc({"drops": [{"slot": "head"}, {"item": "minecraft:bone", "name": "A Bone"}]})
    b.walk(schema["world"], doc, "t")
    assert "SlotDrop.slot" in b.bound
    assert "ItemDrop.item" in b.bound, "the second record branch must be reachable"
    assert "ItemDrop.name" in b.bound
    assert not (set(b.bound) - set(units)), "every recorded id must be a real unit"


def test_option_wrapped_union_keeps_the_declaring_type_name():
    """`Option<Horizon>` names the variant after Horizon, never after the site.

    Losing the name here is the worst kind of silent failure: the walk reports a
    hit at a name no unit has, and the real unit reads as unbound. Both halves
    stay green and the gate proves nothing.
    """
    schema = _schema({"horizon": {"anyOf": [{"$ref": "#/$defs/Horizon"}, {"type": "null"}]}})
    schema["world"]["$defs"]["Horizon"] = {
        "oneOf": [
            {"const": "void", "type": "string"},
            {"const": "ocean", "type": "string"},
        ]
    }
    e = Enumerator(schema)
    units = e.run()
    assert "Horizon::ocean" in units
    b = Binder(e)
    b.walk(schema["world"], _doc({"horizon": "ocean"}), "t")
    assert "Horizon::ocean" in b.bound
    assert not (set(b.bound) - set(units)), "every recorded id must be a real unit"


def test_anonymous_subschema_members_belong_to_their_site():
    """`TrapEffect.dispense.item`, never `TrapEffect.item`."""
    schema = _schema()
    schema["world"]["$defs"]["TrapEffect"] = {
        "type": "object",
        "properties": {
            "dispense": {
                "type": "object",
                "properties": {"item": {"type": "string"}, "count": {"type": "integer"}},
            }
        },
    }
    schema["world"]["$defs"]["WorldContent"]["properties"]["effect"] = {
        "$ref": "#/$defs/TrapEffect"
    }
    e = Enumerator(schema)
    units = e.run()
    assert "TrapEffect.dispense.item" in units
    assert "TrapEffect.item" not in units
    b = Binder(e)
    b.walk(schema["world"], _doc({"effect": {"dispense": {"item": "i", "count": 1}}}), "t")
    assert "TrapEffect.dispense.item" in b.bound
    assert not (set(b.bound) - set(units))


def test_zero_units_is_refused_not_passed(tmp_path, monkeypatch, capsys):
    """A gate that enumerated nothing must fail loudly, not pass universally."""
    mod = _load_checker()
    monkeypatch.setattr(mod, "schema_export", lambda _d: {})
    monkeypatch.setattr(
        mod, "resolve_delvec", lambda *_a, **_k: pathlib.Path("/nonexistent/delvec")
    )
    prefabs = tmp_path / "prefabs"
    prefabs.mkdir()
    monkeypatch.setattr(sys, "argv", ["check", "--prefabs", str(prefabs)])
    try:
        mod.main()
    except SystemExit as e:
        assert e.code == 1
    else:
        raise AssertionError("an empty unit set must not be a pass")
    assert "ZERO surface units" in capsys.readouterr().err


def test_overlay_must_declare_a_non_empty_binds_set():
    """A redundant overlay is what stops the overlay set growing by reflex."""
    gallery = REPO / "gallery" / "overlays"
    assert gallery.is_dir(), "the gallery must carry its overlays"
    found = 0
    for od in sorted(p for p in gallery.iterdir() if p.is_dir()):
        manifest = json.loads((od / "overlay.json").read_text())
        assert manifest.get("binds"), f"overlay `{od.name}` declares nothing"
        found += 1
    assert found > 0, "zero overlays examined — this assertion bound to nothing"


def test_every_committed_probe_satisfies_the_contract_the_checker_states():
    """The contract is not restated here — it is DRIVEN.

    This assertion used to be hand-written, and it drifted the moment the
    checker learned the demonstration kind: it went on demanding that every
    probe claim a unit, which the tool had stopped implementing, so the red it
    produced was about the test rather than about the gallery. Two hand-written
    authorities on one contract is what caused that, so there is now one —
    `probe_kind` / `probe_discharges` in the checker — and this walks the
    committed manifests through it.

    Scope, stated rather than assumed: the pytest job has no `delvec`, so the
    obligations that need one (*this document really is refused, with this
    code*, and *every claimed unit exists*) are the gallery job's, run against
    the real export. What is checkable here is that every committed manifest is
    well formed under the contract and classifies the way it reads.
    """
    probes = REPO / "gallery" / "probes"
    assert probes.is_dir(), "the gallery must carry its refusal probes"
    mod = _load_checker()

    entries = sorted(probes.iterdir())
    kinds: dict[str, str] = {}
    for pd in (p for p in entries if p.is_dir()):
        manifest = json.loads((pd / "probe.json").read_text())
        kind, code, claimed, why = mod.probe_kind(pd.name, manifest)
        kinds[pd.name] = kind
        assert (kind == mod.EXEMPTION) == bool(claimed), "the kind IS what is claimed"
        # A demonstration discharges nothing, so it must survive being offered an
        # EMPTY unit set: anything it tried to discharge would not be a unit and
        # the checker would refuse it by name.
        if kind == mod.DEMONSTRATION:
            assert mod.probe_discharges(pd.name, kind, code, claimed, why, {}, {}) == {}

    n = len(kinds)
    assert n > 0, "zero probes examined — this assertion bound to nothing"
    assert n == len(entries), (
        f"{n} probe(s) examined of {len(entries)} entries under `gallery/probes/` "
        "— a stray entry is a document the gate never runs"
    )


def test_the_probe_contract_refuses_every_way_of_breaking_it():
    """Each obligation, driven directly, in the direction that must red."""
    mod = _load_checker()
    ok = {"code": "DW0001", "units": ["A.b"], "why": "because"}

    for broken, what in (
        ({**ok, "code": None}, "no code at all"),
        ({**ok, "code": "0839"}, "a code that is not a DW code"),
        ({**ok, "why": ""}, "no reason a creator could read"),
    ):
        try:
            mod.probe_kind("p", broken)
        except SystemExit:
            continue
        raise AssertionError(f"a probe manifest with {what} must be refused")

    # A claim is held honest: the unit must exist, and must not already be bound.
    with pytest.raises(SystemExit):
        mod.probe_discharges("p", mod.EXEMPTION, "DW0001", ["A.b"], "w", {}, {})
    with pytest.raises(SystemExit):
        mod.probe_discharges("p", mod.EXEMPTION, "DW0001", ["A.b"], "w", {"A.b": 1}, {"A.b": []})

    # …and both kinds owe the refusal itself, with the code they name.
    for kind in (mod.EXEMPTION, mod.DEMONSTRATION):
        with pytest.raises(SystemExit):
            mod.assert_refused("p", kind, "DW0001", 0, [], "build")
        with pytest.raises(SystemExit):
            mod.assert_refused("p", kind, "DW0001", 1, ["DW0002"], "validate")
        mod.assert_refused("p", kind, "DW0001", 1, ["DW0002", "DW0001"], "validate")  # green
        # A run that died returned no verdict, even when the code it names was
        # printed before it died: killed by a signal (the out-of-memory
        # killer's SIGKILL), a panic's 101, an internal error.
        for dead in (-9, -6, 101, 10):
            with pytest.raises(SystemExit):
                mod.assert_refused("p", kind, "DW0001", dead, ["DW0001"], "build")
        for status in mod.REFUSAL_STATUSES:
            mod.assert_refused("p", kind, "DW0001", status, ["DW0001"], "build")  # green

    # The green case discharges exactly what it claims.
    assert mod.probe_discharges(
        "p", mod.EXEMPTION, "DW0001", ["A.b"], "w", {"A.b": 1}, {}
    ) == {"A.b": {"probe": "p", "code": "DW0001", "why": "w"}}


def test_a_demonstration_discharges_nothing_and_the_verdict_says_so(tmp_path, monkeypatch):
    """The property a future change could silently break, asserted end to end.

    Not on the contract functions but on `main`'s own verdict, because that is
    where a discharge would have to show up. One unit is left unwritten and one
    probe is pointed at it, twice: claiming it (an exemption — discharged, exit
    0) and claiming nothing (a demonstration — still unaccounted, exit 1).

    The pair is what makes the author's free choice of kind safe. If a
    demonstration ever began discharging, the first half would go green and this
    test would fail — which is the whole of the hatch question: the weaker kind
    grants nothing, so picking it can only ever move a unit back into
    `unaccounted`, never out of it.
    """
    mod = _load_checker()
    # Deliberately smaller than `_schema()`: the only unit the gallery below
    # leaves unwritten is `horizon`, so `unaccounted` measures the claim alone.
    export = {
        "world": {
            "title": "Envelope_for_WorldContent",
            "type": "object",
            "properties": {"content": {"$ref": "#/$defs/WorldContent"}},
            "$defs": {
                "WorldContent": {
                    "type": "object",
                    "properties": {"id": {"type": "string"}, "horizon": {"type": "string"}},
                }
            },
        }
    }

    def verdict(claimed: list[str]) -> tuple[int, list[str]]:
        root = tmp_path / ("claims" if claimed else "silent")
        gallery = root / "gallery"
        (gallery / "probes" / "p").mkdir(parents=True)
        (gallery / "world.json").write_text(json.dumps(_doc({"id": "x"})))
        # A probe is the primary plus a declared edit, so this one declares one.
        # Perturbing `id` reaches no unit either way, which keeps `unaccounted`
        # measuring the claim and nothing else.
        (gallery / "probes" / "p" / "probe.json").write_text(
            json.dumps(
                {
                    "code": "DW9999",
                    "units": claimed,
                    "why": "w",
                    "patch": [
                        {"doc": "world.json", "op": "replace", "path": "/content/id", "value": "y"}
                    ],
                }
            )
        )
        prefabs = root / "prefabs"
        prefabs.mkdir()
        report = root / "report.json"
        monkeypatch.setattr(mod, "GALLERY", gallery)
        # …and the DOMAIN's source too, or the miniature materialises the real
        # gallery: `gallery_domain` reads its own `GALLERY`, and a fixture that
        # silently depends on the repository's own documents is a test about
        # something other than what it says.
        monkeypatch.setattr(mod.gallery_domain, "GALLERY", gallery)
        monkeypatch.setattr(mod, "schema_export", lambda _d: export)
        monkeypatch.setattr(
            mod,
            "resolve_delvec",
            lambda *_a, **_k: pathlib.Path("/nonexistent/delvec"),
        )
        monkeypatch.setattr(mod, "run_probe", lambda *_a: (1, ["DW9999"], "validate"))
        monkeypatch.setattr(mod, "prime_store", lambda *_a: None)
        monkeypatch.setattr(
            sys, "argv", ["check", "--prefabs", str(prefabs), "--report", str(report)]
        )
        rc = mod.main()
        return rc, json.loads(report.read_text())["unaccounted"]

    rc, unaccounted = verdict([])
    assert (rc, unaccounted) == (1, ["WorldContent.horizon"]), (
        "a probe that claims nothing must discharge nothing — a demonstration "
        f"that let the gate pass would be the escape hatch: {unaccounted}"
    )

    rc, unaccounted = verdict(["WorldContent.horizon"])
    assert rc == 0 and unaccounted == [], (
        "…and the SAME probe claiming the unit does discharge it, so the "
        f"difference measured above is the claim and nothing else: {unaccounted}"
    )


def test_a_zero_compiler_binding_reds_rather_than_being_printed(tmp_path):
    """A verdict nothing acts on is not a gate.

    `read_build_ledgers` has always documented itself as *the caller reds on the
    ones the gallery writes*, and `--build-out`'s own help text says a zero
    binding is a red. Neither was true: the list was computed, printed in the
    summary line and written into the report, and `main` returned 0 regardless.
    That is worse than an absent check, because the printed count reads as a
    check that ran — a build whose watch ledger had stopped binding to anything
    would have said so on stdout and merged green.
    """
    mod = _load_checker()
    out = tmp_path / "build"
    (out / "validation").mkdir(parents=True)
    (out / "validation" / "bound.json").write_text(json.dumps({"examined": 4}))
    (out / "validation" / "stalled.json").write_text(json.dumps({"examined": 0}))

    ledgers, zeroes = mod.read_build_ledgers(out)
    assert len(ledgers) == 2, "both ledgers were read"
    assert zeroes == ["stalled.json: `examined` is 0"], (
        "the zero is named rather than counted, so the reader knows WHICH proof "
        f"stopped binding: {zeroes}"
    )

    # …and the gate is wired to that list. The source is read rather than
    # `main()` driven end to end, because reaching this branch needs a real
    # schema export, a real gallery walk and a real build tree — and a test that
    # needs all three to prove one `return 1` is a test nobody keeps green.
    src = (REPO / "tools" / "ci" / "check-gallery-coverage.py").read_text()
    assert "if zero_bindings:" in src, "the list must gate, not merely print"
    body = src.split("if zero_bindings:", 1)[1].split("\n    return 0", 1)[0]
    assert "return 1" in body, "a zero binding must fail the run"


def test_a_furniture_exclusion_that_withholds_nothing_is_a_zero_binding(tmp_path):
    """spec-0065 §9.8, on the gallery: a placed table (`examined` ≥ 1) that
    withholds no standable cell from walking is a zero binding, named as such —
    as is a gallery build that placed no furniture at all."""
    mod = _load_checker()
    out = tmp_path / "build"
    (out / "validation").mkdir(parents=True)
    ledger = out / "validation" / "furniture-gate.json"
    ledger.write_text(json.dumps({"examined": 1, "withheld": 7}))
    assert mod.read_build_ledgers(out)[1] == []
    ledger.write_text(json.dumps({"examined": 1, "withheld": 0}))
    assert mod.read_build_ledgers(out)[1] == ["furniture-gate.json: `withheld` is 0"]
    ledger.write_text(json.dumps({"examined": 0, "withheld": 0}))
    assert mod.read_build_ledgers(out)[1] == [
        "furniture-gate.json: `examined` is 0",
        "furniture-gate.json: `withheld` is 0",
    ]


def test_a_teleport_ledger_with_no_link_or_no_gather_is_a_zero_binding(tmp_path):
    """spec-0083 §8: the gallery binds one link and one gather, so either column
    of `teleport-gate.json`'s partition reading zero is a proof that stopped
    reaching what the gallery writes — named, so the reader knows which."""
    mod = _load_checker()
    out = tmp_path / "build"
    (out / "validation").mkdir(parents=True)
    ledger = out / "validation" / "teleport-gate.json"
    ledger.write_text(json.dumps({"teleports": {"declared": 2, "links": 1, "gathers": 1}}))
    assert mod.read_build_ledgers(out)[1] == []
    ledger.write_text(json.dumps({"teleports": {"declared": 1, "links": 0, "gathers": 1}}))
    assert mod.read_build_ledgers(out)[1] == ["teleport-gate.json: `teleports.links` is 0"]
    ledger.write_text(json.dumps({"teleports": {"declared": 1, "links": 1, "gathers": 0}}))
    assert mod.read_build_ledgers(out)[1] == ["teleport-gate.json: `teleports.gathers` is 0"]


def test_the_patch_declaration_is_refused_every_way_of_being_unreadable():
    """Shape, driven directly. Whether an edit APPLIES is `gallery_domain`'s half.

    The two are separate on purpose and the reader is told which happened: a
    malformed `op` is somebody typing, a pointer the primary no longer holds is
    the gallery having moved under a probe that was right when it was written —
    and only the second one is the drift this mechanism exists to make loud.
    """
    mod = _load_checker()
    ok = {"code": "DW0001", "units": [], "why": "because"}
    good = {"doc": "world.json", "op": "replace", "path": "/content/difficulty", "value": "peaceful"}
    assert mod.probe_patch("p", {**ok, "patch": [good]}) == [good]
    assert mod.probe_patch("p", ok) == [], "a probe with no patch declares none"

    for broken, what in (
        ({**good, "op": "set"}, "a verb that is not one of the three"),
        ({**good, "op": None}, "no verb at all"),
        ({k: v for k, v in good.items() if k != "doc"}, "no document"),
        ({**good, "doc": ""}, "an empty document name"),
        ({**good, "path": "content/difficulty"}, "a path that is not a JSON pointer"),
        ({**good, "path": None}, "no path"),
        ({k: v for k, v in good.items() if k != "value"}, "a replace with no value"),
    ):
        try:
            mod.probe_patch("p", {**ok, "patch": [broken]})
        except SystemExit:
            continue
        raise AssertionError(f"a patch edit with {what} must be refused")

    for shape in ("not a list", {"doc": "x"}):
        with pytest.raises(SystemExit):
            mod.probe_patch("p", {**ok, "patch": shape if isinstance(shape, str) else [shape, 3]})


def test_a_probe_that_perturbs_nothing_is_refused_by_name(tmp_path, monkeypatch):
    """A probe that is the primary demonstrates nothing, and says so before delvec runs.

    Reachable by an ordinary migration going one step too far — drop the copies,
    forget the patch — and NOT caught by `assert_refused`, which asks only
    whether the document was refused with the named code. A no-op probe IS the
    primary, so the day the primary itself is refused every one of them passes
    that check for a reason none of them names, which is the vacuity in its
    purest form. The refusal fires ahead of the compiler for the same reason it
    is worth having: *this probe perturbs nothing* is a different sentence from
    *this probe was accepted*, and only the first says what to do.
    """
    mod = _load_checker()
    gallery = tmp_path / "gallery"
    (gallery / "probes" / "p").mkdir(parents=True)
    (gallery / "world.json").write_text(json.dumps(_doc({"id": "x"})))
    (gallery / "probes" / "p" / "probe.json").write_text(
        json.dumps({"code": "DW9999", "units": [], "why": "w"})
    )
    prefabs = tmp_path / "prefabs"
    prefabs.mkdir()
    monkeypatch.setattr(mod, "GALLERY", gallery)
    monkeypatch.setattr(mod.gallery_domain, "GALLERY", gallery)
    monkeypatch.setattr(mod, "schema_export", lambda _d: _schema())
    monkeypatch.setattr(
        mod, "resolve_delvec", lambda *_a, **_k: pathlib.Path("/nonexistent/delvec")
    )
    monkeypatch.setattr(mod, "run_probe", lambda *_a: (1, ["DW9999"], "validate"))
    monkeypatch.setattr(mod, "prime_store", lambda *_a: None)
    monkeypatch.setattr(sys, "argv", ["check", "--prefabs", str(prefabs)])
    with pytest.raises(SystemExit):
        mod.main()

    # …and the SAME probe with one declared edit gets past this refusal, so what
    # was measured is the perturbation and not some other objection.
    (gallery / "probes" / "p" / "probe.json").write_text(
        json.dumps(
            {
                "code": "DW9999",
                "units": [],
                "why": "w",
                "patch": [{"doc": "world.json", "op": "replace", "path": "/content/id", "value": "y"}],
            }
        )
    )
    mod.main()


def test_the_gate_names_the_probe_in_a_materialisation_refusal():
    """`gallery_domain` raises; a refusal that does not say WHICH probe is a search."""
    mod = _load_checker()
    with pytest.raises(SystemExit):
        mod.materialise_point("probe", REPO / "gallery" / "probes" / "peaceful-difficulty", REPO)


def test_the_binding_line_states_the_patch_figures():
    """A count nobody prints is a count nobody can contradict (CLAUDE.md)."""
    src = (REPO / "tools" / "ci" / "check-gallery-coverage.py").read_text()
    for phrase in ("probe patches:", "probe(s) examined", "JSON path(s) touched"):
        assert phrase in src, f"the binding line no longer states `{phrase}`"


def test_a_loop_ledger_that_binds_nothing_is_a_zero_binding(tmp_path):
    """spec-0086 §8 on the gallery: a loop ledger reading no loop, a row with no
    eye or no visible cell, or no exercise step, is named as a zero binding — as
    is a path that exercises a loop with no ledger beside it."""
    mod = _load_checker()
    out = tmp_path / "build"
    (out / "validation").mkdir(parents=True)
    row = {"id": "loop/long-gallery", "eyes": 15, "visible": 144, "slab_cells": 9,
           "configurations": 10, "exercise": [{"step": 9, "times": 2}]}
    ledger = out / "validation" / "loop-gate.json"
    ledger.write_text(json.dumps({"loops": 1, "rows": [row]}))
    assert mod.read_build_ledgers(out)[1] == []
    ledger.write_text(json.dumps({"loops": 1, "rows": [{**row, "visible": 0, "exercise": []}]}))
    assert mod.read_build_ledgers(out)[1] == [
        "loop-gate.json: `loop/long-gallery.visible` is 0",
        "loop-gate.json: `loop/long-gallery` has no exercise step",
    ]
    ledger.write_text(json.dumps({"loops": 0, "rows": []}))
    assert mod.read_build_ledgers(out)[1] == ["loop-gate.json: `loops` is 0"]
    ledger.unlink()
    (out / "critical-path.json").write_text(json.dumps({"steps": [{"action": "loop"}]}))
    zeroes = mod.read_build_ledgers(out)[1]
    assert len(zeroes) == 1 and zeroes[0].startswith("loop-gate.json: absent"), zeroes


def test_a_threshold_ledger_that_judges_no_trigger_is_a_zero_binding(tmp_path):
    """DW1044 on the gallery: the gallery declares a walk-fired trigger its
    critical path relies on, so a `threshold-gate.json` judging none is a proof
    that stopped reaching what the gallery writes — read through the shared
    `examined` rule — as is a path that performs a trigger with no ledger beside
    it."""
    mod = _load_checker()
    out = tmp_path / "build"
    (out / "validation").mkdir(parents=True)
    row = {"code": "DW1044", "performed": 7, "judged": 1, "examined": 1, "entered": 1,
           "no_debt": 5, "by_hand": 1, "carried": 0}
    ledger = out / "validation" / "threshold-gate.json"
    ledger.write_text(json.dumps(row))
    (out / "critical-path.json").write_text(json.dumps({"steps": [{"action": "trigger"}]}))
    assert mod.read_build_ledgers(out)[1] == []
    ledger.write_text(json.dumps({**row, "judged": 0, "examined": 0, "entered": 0, "no_debt": 6}))
    assert mod.read_build_ledgers(out)[1] == ["threshold-gate.json: `examined` is 0"]
    ledger.unlink()
    zeroes = mod.read_build_ledgers(out)[1]
    assert len(zeroes) == 1 and zeroes[0].startswith("threshold-gate.json: absent"), zeroes


def test_a_party_ledger_that_binds_no_join_or_carrier_is_a_zero_binding(tmp_path):
    """spec-0018 on the gallery: the gallery declares an AND-join and a
    `carrier: one` give, so a `party-division.json` binding no `party_join`
    template or no two-player carrier template is a zero, as is a suite with no
    party ledger beside it."""
    mod = _load_checker()
    out = tmp_path / "build"
    (out / "validation").mkdir(parents=True)
    row = {"objectives": 19, "and_joins": 1, "and_joins_bound": 1, "carrier_one": 1,
           "carrier_one_judged": 1, "min_players": 1}
    ledger = out / "validation" / "party-division.json"
    ledger.write_text(json.dumps(row))
    assert mod.read_build_ledgers(out)[1] == []
    ledger.write_text(json.dumps({**row, "and_joins_bound": 0}))
    assert mod.read_build_ledgers(out)[1] == ["party-division.json: `and_joins_bound` is 0"]
    ledger.write_text(json.dumps({**row, "carrier_one_judged": 0}))
    assert mod.read_build_ledgers(out)[1] == ["party-division.json: `carrier_one_judged` is 0"]
    ledger.unlink()
    assert mod.read_build_ledgers(out)[1] == []
    (out / "packtest-datapack").mkdir()
    zeroes = mod.read_build_ledgers(out)[1]
    assert len(zeroes) == 1 and zeroes[0].startswith("party-division.json: absent"), zeroes


def test_a_signal_ledger_with_an_arm_unbound_is_a_zero_binding(tmp_path):
    """DW1047 on the gallery (spec-0146 §10): the gallery binds every arm of the
    rule, so a `signal.json` reading zero readers judged, readers reading above,
    relays at rest, origins or shut-gate cells is a rule that stopped
    reaching what the gallery writes, as is a reader left unjudged and a build
    that assembled a world with no ledger beside it."""
    mod = _load_checker()
    out = tmp_path / "build"
    (out / "validation").mkdir(parents=True)
    row = {"code": "DW1047", "readers": 40, "readers_judged": 40, "reading_above": 1,
           "in_gate": 0, "gate_cells": 5, "readers_written": 6, "sources": 9, "entries": 2,
           "relays_at_rest": 2, "origins": 5, "origins_written": 1, "pair_count": 0}
    ledger = out / "validation" / "signal.json"
    ledger.write_text(json.dumps(row))
    assert mod.read_build_ledgers(out)[1] == []
    for k in ("readers_judged", "reading_above", "relays_at_rest", "gate_cells"):
        ledger.write_text(json.dumps({**row, k: 0}))
        zeroes = mod.read_build_ledgers(out)[1]
        assert f"signal.json: `{k}` is 0" in zeroes, (k, zeroes)
    ledger.write_text(json.dumps({**row, "entries": 0, "origins": 0}))
    assert mod.read_build_ledgers(out)[1] == [
        "signal.json: `origins (entries + other origins)` is 0"
    ]
    ledger.write_text(json.dumps({**row, "readers_judged": 39}))
    assert mod.read_build_ledgers(out)[1] == [
        "signal.json: 39 reader(s) judged of 40 that may hold one"
    ]
    ledger.unlink()
    assert mod.read_build_ledgers(out)[1] == []
    (out / "validation" / "resource-cost.json").write_text(json.dumps({"cells": 1}))
    zeroes = mod.read_build_ledgers(out)[1]
    assert len(zeroes) == 1 and zeroes[0].startswith("signal.json: absent"), zeroes


def test_an_act_ledger_that_judges_no_title_is_a_zero_binding(tmp_path):
    """spec-0114 §9.6 on the gallery: its objectives carry titles, so an
    `act-gate.json` judging none is a proof that stopped reaching what the
    gallery writes — read through the shared `examined` rule — and an English
    build with no act ledger at all is one whose titles nothing read."""
    mod = _load_checker()
    out = tmp_path / "build"
    (out / "validation").mkdir(parents=True)
    row = {"code": "DW1045", "objectives": 20, "titled": 18, "judged": 18, "examined": 18,
           "unknown": [], "untitled": 2, "refused": 0}
    ledger = out / "validation" / "act-gate.json"
    ledger.write_text(json.dumps(row))
    assert mod.read_build_ledgers(out)[1] == []
    ledger.write_text(json.dumps({**row, "judged": 0, "examined": 0}))
    assert mod.read_build_ledgers(out)[1] == ["act-gate.json: `examined` is 0"]
    ledger.unlink()
    assert mod.read_build_ledgers(out)[1] == [], "no path, no objective proven: nothing owed"
    (out / "critical-path.json").write_text(
        json.dumps({"steps": [{"action": "reach", "objective": "obj/x"}]})
    )
    zeroes = mod.read_build_ledgers(out)[1]
    assert len(zeroes) == 1 and zeroes[0].startswith("act-gate.json: absent"), zeroes


def test_a_code_counts_only_where_the_run_refused_with_it():
    # Perturbed toward the vacuous shape: a run refused for one reason that
    # WARNED with the probe's code would otherwise pass as refused with it.
    mod = _load_checker()
    row = {"stage": "", "path": "", "message": ""}
    lines = "\n".join(
        [
            json.dumps({"code": "DW0001", "severity": "warning", **row}),
            json.dumps({"code": "DW0002", "severity": "error", **row}),
            "DW0003 [error] not json",
        ]
    )
    r = mod.subprocess.CompletedProcess([], 3, lines, "")
    assert mod._codes(r) == ["DW0002"]


def _sharded_gallery(tmp_path, monkeypatch, probes: int):
    """A miniature gallery whose unwritten units are each discharged by one probe.

    `horizon_<i>` is written nowhere; probe `p<i>` claims it, and one more probe
    claims nothing (a demonstration). The verdict is green only when every
    claiming probe was examined, so a shard set that drops a probe reds.
    """
    mod = _load_checker()
    props = {"id": {"type": "string"}}
    props.update({f"horizon_{i}": {"type": "string"} for i in range(probes)})
    export = {
        "world": {
            "title": "Envelope_for_WorldContent",
            "type": "object",
            "properties": {"content": {"$ref": "#/$defs/WorldContent"}},
            "$defs": {"WorldContent": {"type": "object", "properties": props}},
        }
    }
    gallery = tmp_path / "gallery"
    gallery.mkdir()
    (gallery / "world.json").write_text(json.dumps(_doc({"id": "x"})))
    patch = [{"doc": "world.json", "op": "replace", "path": "/content/id", "value": "y"}]
    for i in range(probes):
        (gallery / "probes" / f"p{i}").mkdir(parents=True)
        (gallery / "probes" / f"p{i}" / "probe.json").write_text(
            json.dumps(
                {"code": "DW9999", "units": [f"WorldContent.horizon_{i}"], "why": "w", "patch": patch}
            )
        )
    (gallery / "probes" / "demo").mkdir()
    (gallery / "probes" / "demo" / "probe.json").write_text(
        json.dumps({"code": "DW9999", "units": [], "why": "w", "patch": patch})
    )
    prefabs = tmp_path / "prefabs"
    prefabs.mkdir()
    monkeypatch.setattr(mod, "GALLERY", gallery)
    monkeypatch.setattr(mod.gallery_domain, "GALLERY", gallery)
    monkeypatch.setattr(mod, "schema_export", lambda _d: export)
    monkeypatch.setattr(mod, "resolve_delvec", lambda *_a, **_k: pathlib.Path("/nonexistent/delvec"))
    ran: list[str] = []

    def run_probe(_delvec, dest, *_a):
        ran.append(pathlib.Path(dest).name)
        return (1, ["DW9999"], "validate")

    monkeypatch.setattr(mod, "run_probe", run_probe)
    monkeypatch.setattr(mod, "prime_store", lambda *_a: None)

    def main(*argv: str) -> int:
        monkeypatch.setattr(sys, "argv", ["check", "--prefabs", str(prefabs), *argv])
        return mod.main()

    return mod, gallery, main, ran


def test_the_shards_together_state_the_whole_runs_verdict(tmp_path, monkeypatch):
    """N shards then the aggregate: every probe run once, the report the whole run writes."""
    mod, _gallery, main, ran = _sharded_gallery(tmp_path, monkeypatch, probes=7)
    whole = tmp_path / "whole.json"
    assert main("--report", str(whole)) == 0
    assert sorted(ran) == sorted([f"p{i}" for i in range(7)] + ["demo"])

    ran.clear()
    shards = tmp_path / "shards"
    shards.mkdir()
    for k in (1, 2, 3):
        assert main("--shard", f"{k}/3", "--shard-report", str(shards / f"{k}.json")) == 0
        examined = json.loads((shards / f"{k}.json").read_text())["probes"]
        assert examined, f"shard {k} of 3 examined nothing"
    assert sorted(ran) == sorted([f"p{i}" for i in range(7)] + ["demo"]), (
        f"each probe runs in exactly one shard: {sorted(ran)}"
    )

    ran.clear()
    agg = tmp_path / "agg.json"
    assert main("--shard-reports", str(shards), "--report", str(agg)) == 0
    assert ran == [], "the aggregate runs no probe"
    assert json.loads(agg.read_text()) == json.loads(whole.read_text())


def test_a_missing_shard_reds_the_aggregate(tmp_path, monkeypatch):
    """Drop one shard's report: the probes it held were examined by nothing."""
    _mod, _gallery, main, _ran = _sharded_gallery(tmp_path, monkeypatch, probes=7)
    shards = tmp_path / "shards"
    shards.mkdir()
    for k in (1, 2, 3):
        main("--shard", f"{k}/3", "--shard-report", str(shards / f"{k}.json"))
    (shards / "2.json").unlink()
    with pytest.raises(SystemExit):
        main("--shard-reports", str(shards))


def test_a_shard_that_examined_a_different_partition_reds_the_aggregate(tmp_path, monkeypatch):
    """A report naming a probe outside its partition (or missing one) is refused by name."""
    _mod, _gallery, main, _ran = _sharded_gallery(tmp_path, monkeypatch, probes=7)
    shards = tmp_path / "shards"
    shards.mkdir()
    for k in (1, 2, 3):
        main("--shard", f"{k}/3", "--shard-report", str(shards / f"{k}.json"))
    assert main("--shard-reports", str(shards)) == 0
    # Every probe is still examined somewhere; only shard 3's claim is wrong.
    r = json.loads((shards / "3.json").read_text())
    r["probes"] += json.loads((shards / "1.json").read_text())["probes"][:1]
    (shards / "3.json").write_text(json.dumps(r))
    with pytest.raises(SystemExit):
        main("--shard-reports", str(shards))


def test_a_shard_reported_twice_reds_the_aggregate(tmp_path, monkeypatch):
    """N reports, one per K: a second report of shard 1 is not a set the matrix produced."""
    _mod, _gallery, main, _ran = _sharded_gallery(tmp_path, monkeypatch, probes=7)
    shards = tmp_path / "shards"
    shards.mkdir()
    for k in (1, 2, 3):
        main("--shard", f"{k}/3", "--shard-report", str(shards / f"{k}.json"))
    (shards / "1b.json").write_text((shards / "1.json").read_text())
    with pytest.raises(SystemExit):
        main("--shard-reports", str(shards))


def test_a_probe_changed_after_its_shard_ran_reds_the_aggregate(tmp_path, monkeypatch):
    """The aggregate re-hashes each probe: a record of other files is not this probe's."""
    _mod, gallery, main, _ran = _sharded_gallery(tmp_path, monkeypatch, probes=4)
    shards = tmp_path / "shards"
    shards.mkdir()
    for k in (1, 2):
        main("--shard", f"{k}/2", "--shard-report", str(shards / f"{k}.json"))
    assert main("--shard-reports", str(shards)) == 0
    m = gallery / "probes" / "p0" / "probe.json"
    m.write_text(m.read_text().replace('"why": "w"', '"why": "changed"'))
    with pytest.raises(SystemExit):
        main("--shard-reports", str(shards))


def test_a_shard_with_no_probe_is_red(tmp_path, monkeypatch, capsys):
    """More shards than probes: the empty shard examines nothing and says so."""
    _mod, _gallery, main, _ran = _sharded_gallery(tmp_path, monkeypatch, probes=1)
    with pytest.raises(SystemExit):
        main("--shard", "3/3", "--shard-report", str(tmp_path / "3.json"))
    assert "ZERO" in capsys.readouterr().err


def test_a_content_file_edit_is_a_whole_file_and_refused_where_it_misses(tmp_path):
    """spec-0144 §11: a probe's patch may add, replace or remove a file under
    `content/`, the file's text as the value; one that misses is a refusal."""
    import gallery_domain

    mod = _load_checker()
    ok = {"code": "DW0001", "units": [], "why": "because"}
    add = {"doc": "content/function/x.mcfunction", "op": "add", "value": "say x\n"}
    assert mod.probe_patch("p", {**ok, "patch": [add]}) == [add]
    for broken, what in (
        ({**add, "path": "/x"}, "a pointer into a file edited whole"),
        ({k: v for k, v in add.items() if k != "value"}, "an add with no text"),
        ({**add, "value": {"text": "x"}}, "a value that is not text"),
    ):
        with pytest.raises(SystemExit):
            mod.probe_patch("p", {**ok, "patch": [broken]})
        del what

    dest = tmp_path / "point"
    (dest / "content" / "function").mkdir(parents=True)
    (dest / "content" / "function" / "here.mcfunction").write_text("say here\n")
    gallery_domain._apply_file_op(dest, add)
    assert (dest / "content/function/x.mcfunction").read_text() == "say x\n"
    gallery_domain._apply_file_op(
        dest, {"doc": "content/function/here.mcfunction", "op": "replace", "value": "say there\n"}
    )
    assert (dest / "content/function/here.mcfunction").read_text() == "say there\n"
    gallery_domain._apply_file_op(dest, {"doc": "content/function/x.mcfunction", "op": "remove"})
    assert not (dest / "content/function/x.mcfunction").exists()
    for miss in (
        {"doc": "content/function/here.mcfunction", "op": "add", "value": "x"},
        {"doc": "content/function/gone.mcfunction", "op": "replace", "value": "x"},
        {"doc": "content/function/gone.mcfunction", "op": "remove"},
        {"doc": "content/../world.json", "op": "add", "value": "x"},
        {"doc": "content/function/new.mcfunction", "op": "add", "value": "x", "path": "/a"},
    ):
        with pytest.raises(gallery_domain.PatchError):
            gallery_domain._apply_file_op(dest, miss)


def test_a_ledgered_stage_is_bound_from_the_build_and_unbound_without_it(tmp_path):
    """spec-0144 §11: the `content` stage names the ledger its document is in;
    its units bind from that document and from nothing a campaign directory holds."""
    import gallery_units

    stage = {
        "title": "Content",
        "x-delvewright-ledger": {"file": "validation/content.json", "pointer": "/binds"},
        "type": "object",
        "properties": {
            "kinds": {
                "type": "array",
                "items": {"oneOf": [{"type": "string", "const": k} for k in ("function", "tags/item")]},
            }
        },
    }
    export = {**_schema(), "content": stage}
    assert "content" not in gallery_units.stage_files(export), "no stage document is looked for"
    assert gallery_units.ledger_stages(export) == {"content": ("validation/content.json", "/binds")}
    e = Enumerator(export)
    units = e.run()
    assert {"Content.kinds::function", "Content.kinds::tags/item"} <= set(units)

    mod = _load_checker()
    out = tmp_path / "build"
    (out / "validation").mkdir(parents=True)
    (out / "validation/content.json").write_text(json.dumps({"binds": {"kinds": ["function"]}}))
    doc = mod.ledger_document(out, "validation/content.json", "/binds")
    b = Binder(e)
    b.walk(stage, doc, "build")
    assert "Content.kinds::function" in b.bound
    assert "Content.kinds::tags/item" not in b.bound, "a kind the build shipped no file of is unbound"
    with pytest.raises(SystemExit):
        mod.ledger_document(out, "validation/content.json", "/nothing")
    with pytest.raises(SystemExit):
        mod.ledger_document(tmp_path / "elsewhere", "validation/content.json", "/binds")


def test_a_trial_probe_is_held_to_its_declaration_and_claims_nothing():
    """spec-0149 §14: a probe the build accepts and whose own trial plan names
    its code is handed to `gallery trials`; here it must declare the arm and
    step it is red at, and claim no unit."""
    mod = _load_checker()
    mod.assert_trial_probe("p", mod.DEMONSTRATION, "DW1168", {"arm": "a", "step": 2})  # green
    mod.assert_trial_probe("p", mod.DEMONSTRATION, "DW1170", {"arm": "a", "step": None})  # green
    for kind, trial in (
        (mod.EXEMPTION, {"arm": "a", "step": 2}),
        (mod.DEMONSTRATION, None),
        (mod.DEMONSTRATION, {"step": 2}),
        (mod.DEMONSTRATION, {"arm": "a"}),
    ):
        with pytest.raises(SystemExit):
            mod.assert_trial_probe("p", kind, "DW1168", trial)


def test_trial_codes_reads_the_line_tables_of_the_plan(tmp_path):
    mod = _load_checker()
    assert mod.gallery_domain.trial_codes(tmp_path) == set()
    (tmp_path / "validation").mkdir()
    (tmp_path / "validation" / "trial-plan.json").write_text(
        json.dumps(
            {
                "trials": [
                    {"lines": [{"code": "DW1168"}, {"code": "DW1177"}]},
                    {"lines": [{"code": "DW1169"}]},
                ]
            }
        )
    )
    assert mod.gallery_domain.trial_codes(tmp_path) == {"DW1168", "DW1169", "DW1177"}
    (tmp_path / "validation" / "trial-plan.json").write_text(json.dumps({"trials": []}))
    assert mod.gallery_domain.trial_codes(tmp_path) == set(), "a plan with no trial names no code"


def test_a_probe_is_seeded_with_hard_links_to_the_primarys_store(tmp_path):
    """Each proof file of the primary's store is linked, not copied, into the
    probe's `.out/proofs/`, and a stale store there is replaced whole."""
    mod = _load_checker()
    store = tmp_path / "primary" / ".out" / "proofs"
    store.mkdir(parents=True)
    for name in ("a-check-1.proof", "a-check-2.proof"):
        (store / name).write_bytes(name.encode())
    campaign = tmp_path / "probe"
    stale = campaign / ".out" / "proofs" / "stale.proof"
    stale.parent.mkdir(parents=True)
    stale.write_bytes(b"stale")
    mod.seed_store(store, campaign)
    seeded = sorted(p.name for p in (campaign / ".out" / "proofs").iterdir())
    assert seeded == ["a-check-1.proof", "a-check-2.proof"]
    for name in seeded:
        assert (campaign / ".out" / "proofs" / name).stat().st_ino == (store / name).stat().st_ino


def test_a_store_holding_a_directory_is_refused(tmp_path):
    mod = _load_checker()
    store = tmp_path / "proofs"
    (store / "nested").mkdir(parents=True)
    with pytest.raises(SystemExit):
        mod.seed_store(store, tmp_path / "probe")
