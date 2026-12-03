"""The DW-code gate's own uniqueness check (`tools/ci/check-dw-codes.py`).

The collision this pins, from the field: two branches developed in parallel each
picked "the next free DW code" against the main they branched from, and the merge
shipped ONE number for TWO rules — `DW0352` was simultaneously the map editor's
trap-hardware integrity check and the stealth-onset survivability proof. Every
other gate in the script passed on that pair: both rules were in source, both were
documented, both were tested. Consistency and coverage are structurally blind to
it, which is why uniqueness had to become its own gate.

These tests drive the two detectors over synthetic trees rather than the live
repo, so they keep failing for the right reason as the real catalog grows.
"""

import importlib.util
import json
import pathlib

import pytest

SCRIPT = pathlib.Path(__file__).resolve().parents[1] / "ci" / "check-dw-codes.py"


@pytest.fixture
def gate(tmp_path, monkeypatch):
    """The script loaded as a module, re-rooted at an empty synthetic repo."""
    spec = importlib.util.spec_from_file_location("check_dw_codes", SCRIPT)
    module = importlib.util.module_from_spec(spec)
    assert spec.loader is not None
    spec.loader.exec_module(module)
    crates = tmp_path / "crates"
    crates.mkdir()
    doc = tmp_path / "docs" / "reference" / "compiler.md"
    doc.parent.mkdir(parents=True)
    doc.write_text("", encoding="utf-8")
    monkeypatch.setattr(module, "REPO_ROOT", tmp_path)
    monkeypatch.setattr(module, "CRATES_DIR", crates)
    monkeypatch.setattr(module, "DOC_PATH", doc)
    return module


def _rs(gate, crate: str, name: str, body: str) -> None:
    """A source file under `crates/<crate>/src/`; `name` may carry a module path."""
    path = gate.CRATES_DIR / crate / "src" / name
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(body, encoding="utf-8")


def test_one_code_declared_by_two_constants_is_detected(gate):
    """The exact shape of the `DW0352` collision: one code, two rules, one crate."""
    _rs(gate, "compiler", "edit.rs", 'pub const DW_EDIT_TRAP_HARDWARE: &str = "DW0352";')
    _rs(gate, "compiler", "nav.rs", 'pub const DW_STEALTH_ONSET: &str = "DW0352";')
    owners = gate.declared_constants()["DW0352"]
    assert {name for _, name in owners} == {"DW_EDIT_TRAP_HARDWARE", "DW_STEALTH_ONSET"}
    assert len({name for _, name in owners}) > 1, "the gate's collision predicate"


def test_a_collision_across_crates_is_detected_too(gate):
    """Splitting the rules across crates must not launder the collision."""
    _rs(gate, "compiler", "nav.rs", 'pub const DW_A: &str = "DW0355";')
    _rs(gate, "dsl", "validate.rs", 'pub const DW_B: &str = "DW0355";')
    owners = gate.declared_constants()["DW0355"]
    assert {crate for crate, _ in owners} == {"compiler", "dsl"}
    assert len({name for _, name in owners}) > 1


def test_distinct_codes_and_reused_constant_names_are_not_collisions(gate):
    """The legitimate pattern the gate must never flag: two crates reusing a
    constant NAME for DIFFERENT codes (`DW_INPUT` is DW0710 in delvec schem and
    DW0732 in delvec prefab). Same name, different code = fine; the collision is
    the reverse."""
    _rs(gate, "schem", "diag.rs", 'pub const DW_INPUT: &str = "DW0710";')
    _rs(gate, "admit", "diag.rs", 'pub const DW_INPUT: &str = "DW0732";')
    table = gate.declared_constants()
    assert all(len({n for _, n in owners}) == 1 for owners in table.values())


def test_one_constant_referenced_from_many_files_is_not_a_collision(gate):
    """A single declaration cited all over the codebase is the normal case."""
    _rs(gate, "compiler", "nav.rs", 'pub const DW_STEALTH_ONSET: &str = "DW0355";')
    _rs(gate, "compiler", "emit.rs", "// see DW0355 (the onset proof)\n")
    _rs(gate, "compiler", "plan.rs", "/// Roots the DW0355 proof's start set.\n")
    owners = gate.declared_constants()["DW0355"]
    assert owners == {("compiler", "DW_STEALTH_ONSET")}


def test_two_catalog_rows_for_one_code_are_detected(gate):
    """The documentation half of the collision — two rules, two rows, one code."""
    gate.DOC_PATH.write_text(
        "| Code | Rule |\n"
        "| --- | --- |\n"
        "| `DW0351` | A continuity lint. |\n"
        "| `DW0352` | A world-edits batch writes into trap hardware. |\n"
        "| `DW0352` | A punishing begin-stealth whose grace window cannot be beaten. |\n"
        "| `DW0353` | A gate-region collision. |\n",
        encoding="utf-8",
    )
    counts, detached = gate.catalog_rows()
    assert detached == []
    assert counts["DW0352"] == 2
    assert [c for c, n in counts.items() if n > 1] == ["DW0352"]


def test_a_row_a_blank_line_detached_from_the_catalog_documents_nothing(gate):
    """The page is what the catalog IS. A blank line ends a pipe table, so a row
    below one renders as a paragraph of literal pipes — twenty-one were live in
    `compiler.md` at once, and this gate counted every one as a documented
    diagnostic. It is a finding, never a row and never a silent discard."""
    gate.DOC_PATH.write_text(
        "| Code | Rule |\n"
        "| --- | --- |\n"
        "| `DW0351` | A continuity lint. |\n"
        "\n"
        "| `DW0352` | A world-edits batch writes into trap hardware. |\n",
        encoding="utf-8",
    )
    counts, detached = gate.catalog_rows()
    assert counts == {"DW0351": 1}
    assert [(str(page), lineno) for page, lineno, _ in detached] == [
        ("docs/reference/compiler.md", 5)
    ]
    assert "DW0352" in detached[0][2]


def test_a_code_merely_mentioned_in_prose_does_not_count_as_a_row(gate):
    """Only a catalog ROW introduces a rule; cross-references in pipeline tables
    and prose cite codes constantly and must not read as duplicate definitions."""
    gate.DOC_PATH.write_text(
        "| # | Stage | Module | Codes |\n"
        "| --- | --- | --- | --- |\n"
        "| 10 | Nav checks | `compiler::nav` | `DW0327`/`DW0355` (exit 3) |\n"
        "\n"
        "- **Trap-hardware integrity (`DW0352`).** No batch write may land on it.\n"
        "\n"
        "| Code | Rule |\n"
        "| --- | --- |\n"
        "| `DW0355` | A punishing begin-stealth whose grace window cannot be beaten. |\n",
        encoding="utf-8",
    )
    counts, detached = gate.catalog_rows()
    assert detached == []
    assert counts == {"DW0355": 1}


def test_the_live_repo_has_no_collisions(gate, monkeypatch):
    """Regression guard against the real tree — the check the merge needed."""
    spec = importlib.util.spec_from_file_location("check_dw_codes_live", SCRIPT)
    live = importlib.util.module_from_spec(spec)
    assert spec.loader is not None
    spec.loader.exec_module(live)
    dupes = {
        code: sorted(owners)
        for code, owners in live.declared_constants().items()
        if len({name for _, name in owners}) > 1
    }
    assert dupes == {}, f"two rules share a DW code: {dupes}"
    rows = {code: n for code, n in live.catalog_row_counts().items() if n > 1}
    assert rows == {}, f"a DW code has two catalog rows: {rows}"


# --- the test-coverage gate: coverage means an ASSERTION, not a mention --------
#
# The loophole this closes: `tested_codes` used to be a raw `DW[0-9]{4}` grep over
# whole test files, so a `///` doc comment *naming* a code in a test that never
# touched it read as full coverage. Two real rules were green that way (`DW0304`,
# `DW0309`), plus one whose only reference was the code named in an `.expect`
# failure message while the assertion looked elsewhere (`DW0313`).


def _test_rs(gate, crate: str, name: str, body: str) -> None:
    tests = gate.CRATES_DIR / crate / "tests"
    tests.mkdir(parents=True, exist_ok=True)
    (tests / name).write_text(body, encoding="utf-8")


def test_a_code_only_named_in_a_comment_is_not_covered(gate):
    """The exact false-green: a doc comment citing a rule the test never exercises."""
    _test_rs(
        gate,
        "compiler",
        "solver.rs",
        "/// Branching growth (lifts the old `DW0304` one-terminal limit).\n"
        "#[test]\n"
        "fn branching_two_terminals_both_placed() { assert!(true); }\n",
    )
    assert "DW0304" not in gate.tested_codes()


def test_a_code_only_named_in_a_failure_message_is_not_covered(gate):
    """`.expect(\"must raise DW0313\")` names the code in prose while the assertion
    looks at something else — the test passes whatever code is raised."""
    _test_rs(
        gate,
        "compiler",
        "emit.rs",
        '#[test]\nfn t() {\n'
        '    let msg = f().expect("unsupported sand floor must raise DW0313");\n'
        '    assert!(msg.contains("despawn"));\n'
        "}\n",
    )
    assert "DW0313" not in gate.tested_codes()


def test_a_bare_code_literal_counts_in_every_idiom_the_repo_uses(gate):
    """The matcher must accept the assertion shapes actually written here —
    including the table-driven ones, where the literal sits in an array or tuple
    that a nearby loop asserts over."""
    _test_rs(
        gate,
        "compiler",
        "shapes.rs",
        '#[test]\nfn a() { assert_eq!(d.code, "DW0351"); }\n'
        '#[test]\nfn b() { assert!(diags.iter().any(|d| d.code == "DW0740")); }\n'
        '#[test]\nfn c() { assert!(stderr.contains("DW0732"), "expected it: {stderr}"); }\n'
        '#[test]\nfn d() { for code in ["DW0101", "DW0102"] { assert!(covered(code)); } }\n'
        '#[test]\nfn e() { for (f, x) in [("a.json", "DW0302")] { assert_eq!(run(f), x); } }\n'
        '#[test]\nfn f() { assert!(codes().contains(&"DW0203".to_string())); }\n',
    )
    covered = gate.tested_codes()
    for code in ("DW0351", "DW0740", "DW0732", "DW0101", "DW0102", "DW0302", "DW0203"):
        assert code in covered, code


def test_a_symbolic_constant_counts_but_a_bare_import_does_not(gate):
    """A symbol comparison is a real assertion; an import alone is not a use."""
    _rs(gate, "delvec", "schem/diag.rs", 'pub const DW_STRIP: &str = "DW0700";')
    _test_rs(gate, "delvec", "imports.rs", "use delvec::schem::diag::DW_STRIP;\n")
    assert "DW0700" not in gate.tested_codes()
    _test_rs(
        gate,
        "delvec",
        "imports.rs",
        "use delvec::schem::diag::DW_STRIP;\n"
        "#[test]\nfn t() { assert_eq!(err.code, DW_STRIP); }\n",
    )
    assert "DW0700" in gate.tested_codes()


def test_a_name_two_modules_declare_resolves_through_the_import_path(gate):
    """`DW_INPUT` is `DW0710` in `schem::diag` and `DW0732` in `admit::diag`.
    A test importing admit's credits admit's code and not schem's — a table
    keyed by name alone would credit whichever module sorted last."""
    _rs(gate, "delvec", "schem/diag.rs", 'pub const DW_INPUT: &str = "DW0710";')
    _rs(gate, "delvec", "admit/diag.rs", 'pub const DW_INPUT: &str = "DW0732";')
    _test_rs(
        gate,
        "delvec",
        "audit.rs",
        "use delvec::admit::diag::DW_INPUT;\n"
        "#[test]\nfn t() { assert_eq!(d.code, DW_INPUT); }\n",
    )
    covered = gate.tested_codes()
    assert "DW0732" in covered
    assert "DW0710" not in covered


def test_a_unit_test_sees_its_own_module_through_use_super_star(gate):
    """A `#[cfg(test)] mod tests { use super::*; }` sees the constants of the
    module that holds it — and only those, not a same-named one elsewhere."""
    _rs(gate, "delvec", "schem/diag.rs", 'pub const DW_INPUT: &str = "DW0710";')
    _rs(
        gate,
        "delvec",
        "admit/diag.rs",
        'pub const DW_INPUT: &str = "DW0732";\n'
        "#[cfg(test)]\nmod tests {\n    use super::*;\n"
        "    #[test]\n    fn t() { assert_eq!(d.code, DW_INPUT); }\n}\n",
    )
    covered = gate.tested_codes()
    assert "DW0732" in covered
    assert "DW0710" not in covered


def test_an_out_of_line_test_module_is_test_code(gate):
    """`#[cfg(test)] mod tests;` puts a module's tests in their own file; that
    file is test code exactly as an inline `mod tests { }` is, and its
    `use super::*` sees the module that declares it."""
    _rs(
        gate,
        "delvec",
        "compiler/nav/route/mod.rs",
        'pub const DW_CRITICAL_UNROUTABLE: &str = "DW0311";\n#[cfg(test)]\nmod tests;\n',
    )
    _rs(
        gate,
        "delvec",
        "compiler/nav/route/tests.rs",
        "use super::*;\n#[test]\nfn t() { assert_eq!(e.code, DW_CRITICAL_UNROUTABLE); }\n",
    )
    _rs(gate, "delvec", "compiler/nav/world/mod.rs", 'pub const DW_OTHER: &str = "DW0399";\n')
    _rs(
        gate,
        "delvec",
        "compiler/nav/world/notes.rs",
        "use super::*;\n#[test]\nfn t() { assert_eq!(e.code, DW_OTHER); }\n",
    )
    covered = gate.tested_codes()
    assert "DW0311" in covered
    # A file no `#[cfg(test)] mod` declares is not test code, whatever it holds.
    assert "DW0399" not in covered


def test_an_out_of_line_test_module_at_a_restricted_visibility_is_test_code(gate):
    """The `mod` an out-of-line test module is declared by is read through the
    one visibility rule (`tools/lib/rust_source.py`), so `pub(in …)` and
    `pub(super)` declare it as `mod` alone does."""
    _rs(
        gate,
        "delvec",
        "compiler/nav/route/mod.rs",
        'pub const DW_CRITICAL_UNROUTABLE: &str = "DW0311";\n'
        "#[cfg(test)]\npub(in crate::compiler::nav) mod tests;\n",
    )
    _rs(
        gate,
        "delvec",
        "compiler/nav/route/tests.rs",
        "use super::*;\n#[test]\nfn t() { assert_eq!(e.code, DW_CRITICAL_UNROUTABLE); }\n",
    )
    assert "DW0311" in gate.tested_codes()


def test_a_name_nothing_imports_credits_nothing(gate):
    """A bare name with no `use` line, no glob and no path is not in scope; the
    old crate-wide table would have credited it."""
    _rs(gate, "delvec", "schem/diag.rs", 'pub const DW_STRIP: &str = "DW0700";')
    _test_rs(gate, "delvec", "loose.rs", "#[test]\nfn t() { assert_eq!(err.code, DW_STRIP); }\n")
    assert "DW0700" not in gate.tested_codes()


def test_a_pub_use_re_export_is_followed(gate):
    """`render::diag` is `pub use crate::compiler::view::{diag}` and
    `schem::blocks` is `pub use delvewright_dsl::{blocks}`: a test importing
    through either path reaches the module that declares the constant, across
    the crate boundary too."""
    _rs(gate, "delvec", "compiler/view/diag.rs", 'pub const DW_OUTPUT: &str = "DW0721";')
    _rs(gate, "delvec", "render/mod.rs", "pub use crate::compiler::view::{diag, meta};\n")
    _rs(gate, "dsl", "blocks.rs", 'pub const DW_SHAPE_OMITTED: &str = "DW0735";')
    _rs(gate, "delvec", "schem/mod.rs", "pub use delvewright_dsl::{blocks, split};\n")
    _test_rs(
        gate,
        "delvec",
        "render_cli.rs",
        "use delvec::render::diag::DW_OUTPUT;\n"
        "use delvec::schem::blocks::DW_SHAPE_OMITTED;\n"
        "#[test]\nfn t() { assert_eq!(a, DW_OUTPUT); assert_eq!(b, DW_SHAPE_OMITTED); }\n",
    )
    assert {"DW0721", "DW0735"} <= gate.tested_codes()


def test_a_qualified_path_in_the_body_resolves_without_an_import(gate):
    """`crate::compiler::nav::DW_CAMERA_EYE_OCCLUDED` written out in a unit
    test of another module names the constant as surely as an import."""
    _rs(gate, "delvec", "compiler/nav.rs", 'pub const DW_CAMERA_EYE_OCCLUDED: &str = "DW0724";')
    _rs(
        gate,
        "delvec",
        "compiler/render_plan.rs",
        "#[cfg(test)]\nmod tests {\n    #[test]\n"
        "    fn t() { assert_eq!(d.code, crate::compiler::nav::DW_CAMERA_EYE_OCCLUDED); }\n}\n",
    )
    assert "DW0724" in gate.tested_codes()


def test_comment_stripping_never_eats_a_rust_string(gate):
    """Test fixtures are full of `//` inside JSON and path strings; a naive
    comment stripper would swallow the rest of the line — and with it the
    assertion that follows."""
    _test_rs(
        gate,
        "compiler",
        "raws.rs",
        'const F: &str = r#"{ "url": "https://example.invalid/x" }"#;\n'
        '#[test]\nfn t() { assert_eq!(d.code, "DW0322"); }\n'
        '#[test]\nfn u() { let p = "a//b"; assert!(p.is_empty() || d.code == "DW0323"); }\n',
    )
    covered = gate.tested_codes()
    assert "DW0322" in covered
    assert "DW0323" in covered


def test_a_block_comment_hides_a_code_but_not_the_code_after_it(gate):
    _test_rs(
        gate,
        "compiler",
        "blocks.rs",
        "/* DW0304 is discussed here /* and here */ but never asserted */\n"
        '#[test]\nfn t() { assert_eq!(d.code, "DW0305"); }\n',
    )
    covered = gate.tested_codes()
    assert "DW0304" not in covered
    assert "DW0305" in covered


# ------------------------------------------------------------- exit tier --
#
# The tier decides the process exit status, and it is stated twice — once as
# `ExitTier::…` on the constant, once as a row of the reference's §1 table. Two
# statements of one fact with nothing comparing them is how the reader's copy
# goes stale, so the gate compares them; these drive its two readers.

CATALOG = "| Code | Meaning |\n| --- | --- |\n"
TIER_TABLE = "| Code | What the author changes |\n| --- | --- |\n"


def test_a_declared_tier_is_read_off_the_constant(gate):
    _rs(
        gate,
        "compiler",
        "emit.rs",
        'pub const DW_WAVE_NO_ROOM: DwCode = DwCode::new("DW0312", ExitTier::Analysis);\n'
        'pub const DW_BUILD: DwCode = DwCode::new("DW0300", ExitTier::Build);\n'
        'pub const DW_FENCED: DwCode = DwCode::new("DW0481", ExitTier::Build);\n',
    )
    tiers, unreadable = gate.declared_tiers()
    assert tiers == {"DW0312": "Analysis", "DW0300": "Build", "DW0481": "Build"}
    assert unreadable == []


def test_a_constant_written_through_a_path_is_still_read(gate):
    """Two live constants spell the type or the constructor through a path, and a
    reader demanding the bare name would drop exactly those from the comparison —
    a shrinking denominator, which is this gate passing by looking at less."""
    _rs(
        gate,
        "dsl",
        "prefab.rs",
        'pub const DW_FOOTPRINT_CLASS: crate::DwCode = '
        'crate::DwCode::new("DW0848", crate::ExitTier::Build);\n',
    )
    tiers, unreadable = gate.declared_tiers()
    assert tiers == {"DW0848": "Build"}
    assert unreadable == []


def test_a_tierless_dwcode_constant_is_reported_not_skipped(gate):
    """A declaration the reader cannot parse is a code it cannot judge. Reporting
    it is the difference between a gate and a gate that got smaller."""
    _rs(
        gate,
        "compiler",
        "nav.rs",
        'pub const DW_ODD: DwCode = DwCode::new("DW0399");\n',
    )
    tiers, unreadable = gate.declared_tiers()
    assert tiers == {}
    assert len(unreadable) == 1 and "DW0399" in unreadable[0]


def test_the_tier_table_is_read_and_the_catalog_is_not(gate):
    gate.DOC_PATH.write_text(
        TIER_TABLE
        + "| `DW0210` | the area's lighting declaration |\n"
        + "| `DW0312` | the wave's size |\n"
        + "\n"
        + CATALOG
        + "| `DW0300` | generic build failure |\n"
        + "| `DW0210` | too dark to read |\n",
        encoding="utf-8",
    )
    codes, rows = gate.documented_analysis_codes()
    assert codes == {"DW0210", "DW0312"}
    assert rows == 2
    # …and the catalog reader must not count the tier table's rows, or every code
    # in it reads as a duplicated catalog entry.
    assert gate.catalog_row_counts() == {"DW0300": 1, "DW0210": 1}


def test_an_empty_tier_table_is_a_finding_not_an_empty_agreement(gate):
    """A comparison against nothing agrees with a source declaring nothing. The
    row count is returned so the caller can refuse that answer instead of
    printing it."""
    gate.DOC_PATH.write_text(CATALOG + "| `DW0300` | generic build failure |\n", encoding="utf-8")
    codes, rows = gate.documented_analysis_codes()
    assert codes == set()
    assert rows == 0


# ---------------------------------------------------------------------------
# A constant name the tree uses twice
# ---------------------------------------------------------------------------
#
# `codes::DSL_VERSION` is `DW0102`; `delvewright_dsl::DSL_VERSION` is the campaign
# format's number. The remedy cross-check resolved the code by BARE NAME, so every
# mention of the second read as a mention of the first — and the day the tests
# stopped typing the version out and started deriving it, `DW0102` was charged
# with a move written 6000 characters away in `remedy_reachability.rs`.


def test_an_ambiguous_constant_name_is_matched_through_its_path(gate):
    """The false positive, and that resolving it does not stop the gate seeing
    the unambiguous case."""
    _rs(
        gate,
        "dsl",
        "diagnostic.rs",
        'pub const DSL_VERSION: DwCode = DwCode::new("DW0102", ExitTier::Build);\n'
        'pub const OTHER: DwCode = DwCode::new("DW0855", ExitTier::Build);\n',
    )
    # The OTHER constant is unambiguous and really does prescribe a move.
    _rs(
        gate,
        "dsl",
        "validate.rs",
        'let d = Diagnostic::error(codes::OTHER, "Split the pool: give the campaign a `prefab` it can place");\n',
    )
    assert gate.ambiguous_code_names({"DSL_VERSION", "OTHER"}) == set()
    assert set(gate.codes_that_prescribe_a_move()) == {"DW0855"}

    # Now the tree gains a second, unrelated `DSL_VERSION` — the shape the
    # engine actually has — and a move sits within the window after it.
    _rs(
        gate,
        "dsl",
        "envelope.rs",
        'pub const DSL_VERSION: &str = env!("CARGO_PKG_VERSION");\n'
        'fn later() { let _ = "Split the pool: give the campaign a `prefab` it can place"; }\n',
    )
    assert gate.ambiguous_code_names({"DSL_VERSION", "OTHER"}) == {"DSL_VERSION"}
    assert set(gate.codes_that_prescribe_a_move()) == {"DW0855"}, (
        "DW0102 must not be charged with a move written beside the OTHER DSL_VERSION"
    )


def test_the_qualifier_is_not_applied_to_an_unambiguous_name(gate):
    """Requiring `codes::` everywhere drops the binding from 7 codes to 2 on the
    live tree, because several diagnostics cite a bare `&str` constant. The
    narrowing is bound to the ambiguity, not to taste."""
    _rs(gate, "dsl", "diagnostic.rs", 'pub const LONE: DwCode = DwCode::new("DW0855", ExitTier::Build);\n')
    _rs(
        gate,
        "dsl",
        "validate.rs",
        'let d = Diagnostic::error(LONE, "Split the pool: give the campaign a `prefab` it can place");\n',
    )
    assert gate.ambiguous_code_names({"LONE"}) == set()
    assert set(gate.codes_that_prescribe_a_move()) == {"DW0855"}


# ------------------------------------------- the binary's registry (`--delvec`) --


def _registry(gate, crate: str, body: str):
    _rs(gate, crate, "codes.rs", body)
    tiers, _unreadable = gate.declared_tiers()
    return gate.declared_constants(), tiers, gate.declared_kinds()[0]


DECLS = (
    'delvewright_dsl::dw_code! {\n'
    '    pub const A: DwCode = DwCode::new("DW0901", ExitTier::Build, Kind::Claim(Claim::Declared));\n'
    '}\n'
    'delvewright_dsl::dw_code! {\n'
    '    pub const B: &str = bare("DW0902", Kind::Report(Intent::PlayInLight));\n'
    '}\n'
)
ROWS = [
    {"code": "DW0901", "tier": "Build", "kind": "claim", "claim": "declared", "name": "A", "module": "m"},
    {"code": "DW0902", "tier": None, "kind": "report", "intent": "play-in-light", "name": "B", "module": "m"},
]


def test_a_registry_equal_to_the_declarations_is_green(gate):
    constants, tiers, kinds = _registry(gate, "delvec", DECLS)
    assert gate.registry_errors(ROWS, constants, tiers, kinds) == []
    assert kinds == {
        "DW0901": ("claim", "declared", None),
        "DW0902": ("report", None, "play-in-light"),
    }


def test_a_declaration_the_registry_dropped_reds(gate):
    """A code written outside `dw_code!` is declared and never registered."""
    constants, tiers, kinds = _registry(gate, "delvec", DECLS)
    errors = gate.registry_errors(ROWS[1:], constants, tiers, kinds)
    assert any("ABSENT from `delvec codes`" in e and "DW0901 (A)" in e for e in errors), errors


def test_a_registered_code_no_declaration_spells_reds(gate):
    constants, tiers, kinds = _registry(gate, "delvec", DECLS)
    extra = ROWS + [{"code": "DW0903", "tier": "Build", "kind": "validity", "name": "C", "module": "m"}]
    errors = gate.registry_errors(extra, constants, tiers, kinds)
    assert any("DW0903 (C)" in e for e in errors), errors


def test_a_tier_the_registry_disagrees_on_reds(gate):
    constants, tiers, kinds = _registry(gate, "delvec", DECLS)
    rows = [dict(ROWS[0], tier="Analysis"), ROWS[1]]
    errors = gate.registry_errors(rows, constants, tiers, kinds)
    assert any("DW0901 (A) is tier Analysis" in e for e in errors), errors


def test_a_kind_the_registry_disagrees_on_reds(gate):
    """The kind a declaration spells and the kind the binary registers are one
    fact read twice; a difference in the kind, the claim or the intent reds."""
    constants, tiers, kinds = _registry(gate, "delvec", DECLS)
    for changed in (
        dict(ROWS[0], kind="validity", claim=None),
        dict(ROWS[0], claim="Reachable"),
        dict(ROWS[1], intent="shots-read"),
    ):
        rows = [changed if changed["code"] == r["code"] else r for r in ROWS]
        errors = gate.registry_errors(rows, constants, tiers, kinds)
        assert any(changed["code"] in e and "kind" in e for e in errors), (changed, errors)


def test_a_declaration_with_no_readable_kind_reds(gate):
    """A code the registry lists and the source reading cannot read a kind off
    is a finding, never an absence."""
    constants, tiers, _kinds = _registry(gate, "delvec", DECLS)
    errors = gate.registry_errors(ROWS, constants, tiers, {})
    assert any("declares no kind" in e for e in errors), errors


STAGING_GATE = pathlib.Path(__file__).resolve().parents[1] / "creator" / "staging-gate.py"


def test_a_code_documented_only_outside_the_catalog_is_undocumented_to_both_gates(
    gate, monkeypatch, tmp_path
):
    """The pair: this gate and the staging gate guard one catalog and must read
    it by one rule. A code with its own `###` section and prose but no catalog
    row passed this gate (it counted any mention) while the staging gate refused
    it as having no row. Both now answer from `documented_codes()`."""
    _rs(gate, "compiler", "pair.rs", 'pub const DW_A: &str = "DW0904";\n'
        'pub const DW_B: &str = "DW0905";')
    gate.DOC_PATH.write_text(
        "| Code | Meaning |\n"
        "|------|---------|\n"
        "| `DW0905` | A rule with its row. |\n"
        "\n"
        "### DW0904 — a rule documented only here\n"
        "\n"
        "`DW0904` refuses something, in prose and nowhere else.\n",
        encoding="utf-8",
    )
    assert gate.undocumented_source_codes(gate.source_codes()) == ["DW0904"]

    spec = importlib.util.spec_from_file_location("staging_gate_pair", STAGING_GATE)
    staging = importlib.util.module_from_spec(spec)
    assert spec.loader is not None
    spec.loader.exec_module(staging)
    monkeypatch.setattr(staging, "_load_dw_checker", lambda: gate)
    monkeypatch.setattr(staging, "REPO_ROOT", gate.REPO_ROOT)
    engine = staging.Engine()
    assert engine.dw_documented == gate.documented_codes() == {"DW0905"}
    # The building engine carries both codes, so the only thing left to refuse
    # DW0904 on is the catalog — the property this pair is about.
    (tmp_path / "manifest.json").write_text(
        json.dumps({"delvec_version": "x", "dw_codes": ["DW0904", "DW0905"]}),
        encoding="utf-8",
    )
    ok, why = engine.dw_exists("DW0904", staging.BuildingEngine(tmp_path))
    assert not ok and "no diagnostics-catalog row" in why


# ------------------------------------------- row in page: one record, its module --
#
# A code's row lives on the page of the module that declares it
# (`docs/reference/<crate>/<module path>.md`). The two ways that goes wrong are
# a code with no row anywhere and a row on some other page — the shape a moved
# declaration leaves behind when its row does not move with it.


def _page(gate, rel: str, body: str) -> None:
    path = gate.REPO_ROOT / "docs" / "reference" / rel
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(body, encoding="utf-8")


def test_a_row_on_its_declaring_modules_page_is_placed(gate):
    _rs(gate, "delvec", "compiler/nav.rs", 'pub const DW_A: &str = "DW0301";')
    _rs(gate, "dsl", "diagnostic.rs", "pub mod codes {\n" 'pub const B: &str = "DW0102";\n}')
    _page(gate, "delvec/compiler/nav.md", CATALOG + "| `DW0301` | a nav rule |\n")
    _page(gate, "dsl/diagnostic.md", CATALOG + "| `DW0102` | the dsl version |\n")
    errors, placed, pages = gate.row_in_page_errors()
    assert errors == []
    assert (placed, pages) == (2, 2)


def test_a_row_on_the_wrong_page_reds_naming_the_right_one(gate):
    """The declaration moved from `compiler::nav` to `compiler::timed_gate` and
    the row stayed behind."""
    _rs(gate, "delvec", "compiler/nav.rs", "")
    _rs(gate, "delvec", "compiler/timed_gate.rs", 'pub const DW_A: &str = "DW0301";')
    _page(gate, "delvec/compiler/nav.md", CATALOG + "| `DW0301` | a nav rule |\n")
    errors, placed, _pages = gate.row_in_page_errors()
    assert placed == 0
    assert len(errors) == 1
    assert "docs/reference/delvec/compiler/nav.md:3" in errors[0]
    assert "docs/reference/delvec/compiler/timed_gate.md" in errors[0]


def test_a_row_left_in_compiler_md_is_on_the_wrong_page(gate):
    """`compiler.md` holds the catalog's rules and no module's rows."""
    _rs(gate, "delvec", "compiler/nav.rs", 'pub const DW_A: &str = "DW0301";')
    gate.DOC_PATH.write_text(CATALOG + "| `DW0301` | a nav rule |\n", encoding="utf-8")
    errors, placed, _pages = gate.row_in_page_errors()
    assert placed == 0
    assert any("docs/reference/compiler.md:3" in e and "delvec/compiler/nav.md" in e for e in errors)


def test_a_crate_root_declaration_has_its_page_beside_the_crate_directory(gate):
    _rs(gate, "delvec", "main.rs", 'pub const DW_A: &str = "DW0967";')
    _page(gate, "delvec.md", CATALOG + "| `DW0967` | an output rule |\n")
    errors, placed, _pages = gate.row_in_page_errors()
    assert errors == [] and placed == 1


def test_a_module_page_whose_module_is_gone_reds(gate):
    _rs(gate, "delvec", "compiler/mod.rs", "")
    _page(gate, "delvec/compiler/vanished.md", "# a module that moved\n")
    errors, _placed, pages = gate.row_in_page_errors()
    assert pages == 1
    assert len(errors) == 1 and "delvec/compiler/vanished.md" in errors[0]


def test_a_code_with_no_row_on_any_page_is_undocumented(gate):
    _rs(gate, "delvec", "compiler/nav.rs", 'pub const DW_A: &str = "DW0301";\npub const DW_B: &str = "DW0302";')
    _page(gate, "delvec/compiler/nav.md", CATALOG + "| `DW0301` | a nav rule |\n")
    assert gate.undocumented_source_codes(gate.source_codes()) == ["DW0302"]


def test_the_registry_module_agrees_through_an_inline_module_and_a_raw_identifier(gate):
    _rs(gate, "dsl", "diagnostic.rs", "pub mod codes {\n" 'pub const B: &str = "DW0102";\n}')
    _rs(gate, "delvec", "compiler/loop.rs", 'pub const L: &str = "DW0945";')
    rows = [
        {"code": "DW0102", "name": "B", "module": "delvewright_dsl::diagnostic::codes"},
        {"code": "DW0945", "name": "L", "module": "delvec::compiler::r#loop"},
    ]
    errors, agreed = gate.registry_module_errors(rows, gate.declaring_modules())
    assert errors == [] and agreed == 2


def test_a_registry_module_the_source_reading_does_not_compute_reds(gate):
    _rs(gate, "delvec", "compiler/nav.rs", 'pub const DW_A: &str = "DW0301";')
    rows = [
        {"code": "DW0301", "name": "DW_A", "module": "delvec::compiler::nav::proofs"},
        {"code": "DW0301", "name": "DW_A", "module": "delvewright_dsl::compiler::nav"},
    ]
    errors, agreed = gate.registry_module_errors(rows, gate.declaring_modules())
    assert agreed == 0 and len(errors) == 2


def test_the_live_catalog_has_every_row_on_its_declaring_modules_page():
    """The live tree: every row placed, and the binding is the whole catalog."""
    spec = importlib.util.spec_from_file_location("check_dw_codes_live_pages", SCRIPT)
    live = importlib.util.module_from_spec(spec)
    assert spec.loader is not None
    spec.loader.exec_module(live)
    errors, placed, pages = live.row_in_page_errors()
    assert errors == []
    assert placed == sum(live.catalog_row_counts().values()) > 0
    assert pages > 0
