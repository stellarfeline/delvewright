"""The load check reads the pinned server's own refusals, and states what it bound to.

`tools/lib/load-check.sh` is the one reading of what a booted PackTest server
refused of a shipped datapack (spec-0144 §8). These tests judge the RULE, offline,
over logs recorded from the pinned server (`tools/tests/fixtures/load-check/`, each
the filtered log of a boot over the gallery build plus the plants under
`validation/load-check-plants/`). That the live server still says these lines is
what `validation/load-check-plants.sh` boots; this file is what makes the rule
red when it stops reading them.

Each test prints its binding, and a zero binding is a failure.
"""

import pathlib
import re
import subprocess

import pytest

ROOT = pathlib.Path(__file__).resolve().parents[2]
LIB = ROOT / "tools" / "lib" / "load-check.sh"
PLANTS = ROOT / "validation" / "load-check-plants"
FIXTURES = ROOT / "tools" / "tests" / "fixtures" / "load-check"

# The kinds spec-0144 §3 admits to `content/` that the server loads from a datapack
# directory, as the directory a plant puts its resource under, plus the one broken
# component a JSON resource carries.
ADMITTED_KINDS = {
    "function",
    "tags/function",
    "advancement",
    "predicate",
    "enchantment",
    "tags/item",
    "tags/block",
    "tags/entity_type",
    "tags/enchantment",
}


def sh(script: str, lib: pathlib.Path = LIB) -> subprocess.CompletedProcess:
    return subprocess.run(
        ["bash", "-c", f'. "{lib}"; {script}'], capture_output=True, text=True
    )


def refusals(log: pathlib.Path, lib: pathlib.Path = LIB) -> list[str]:
    res = sh(f'dw_load_refusals "{log}"', lib)
    assert res.returncode == 0, res.stderr
    return res.stdout.splitlines()


def plant_dirs() -> list[pathlib.Path]:
    return sorted(p for p in PLANTS.iterdir() if p.is_dir())


def expect(plant: pathlib.Path) -> tuple[str, list[str]]:
    lines = (plant / "EXPECT").read_text().splitlines()
    return lines[0], lines[1:]


def log_of(plant: pathlib.Path) -> pathlib.Path:
    mode, _ = expect(plant)
    return FIXTURES / ("batch.out" if mode == "batch" else f"{plant.name}.out")


def test_a_clean_boot_has_no_refusal_though_its_log_carries_other_failures():
    log = FIXTURES / "clean.out"
    text = log.read_text()
    # The baseline is not quiet: the server's own properties and EULA lines and
    # the mannequin pose warning are refusals of something else, and must not read
    # as a refusal of a resource.
    assert "Failed to load properties" in text and "Serialization errors" in text
    assert refusals(log) == []
    print(f"clean boot: {len(text.splitlines())} line(s) read, 0 refusals")


def test_every_plant_is_named_by_the_rule_in_its_recorded_log():
    plants = plant_dirs()
    assert plants, "no plant"
    named = wanted = 0
    for plant in plants:
        mode, tuples = expect(plant)
        assert mode in ("batch", "alone"), plant
        assert tuples, f"{plant.name} expects nothing"
        got = set(refusals(log_of(plant)))
        for t in tuples:
            wanted += 1
            assert t in got, f"{plant.name}: the rule did not read `{t}` out of {log_of(plant).name}"
            named += 1
    assert named == wanted > 0
    print(f"plants: {named} of {wanted} expected refusal(s) read from {len(plants)} plant(s)")


def test_every_admitted_kind_and_a_broken_component_have_a_plant():
    kinds = set()
    for plant in plant_dirs():
        files = [f for f in (plant / "data" / "dwplant").rglob("*") if f.is_file()]
        assert len(files) == 1, f"{plant.name} plants {len(files)} file(s), not one"
        rel = files[0].relative_to(plant / "data" / "dwplant").parent.as_posix()
        kinds.add(rel)
        # The resource is named by its plant, so the server's line names the plant.
        assert files[0].name.endswith(".plant"), plant.name
        assert pathlib.Path(files[0].name.removesuffix(".plant")).stem == plant.name.replace("-", "_"), plant.name
    assert ADMITTED_KINDS <= kinds, f"no plant for {sorted(ADMITTED_KINDS - kinds)}"
    # One broken component in a function (a command line) and one in a JSON resource.
    assert (PLANTS / "function-bad-component").is_dir()
    assert (PLANTS / "loot-table-bad-component").is_dir()
    print(f"kinds planted: {len(ADMITTED_KINDS & kinds)} of {len(ADMITTED_KINDS)} admitted, plus 2 components")


def test_a_registry_that_does_not_load_is_read_though_the_server_counts_nothing():
    for name in ("enchantment-bad", "tag-enchantment-missing-entry"):
        got = refusals(FIXTURES / f"{name}.out")
        assert "datapack|vanilla pack set" in got
    # And that log has no `Loaded N advancements`: the binding says so.
    log = FIXTURES / "enchantment-bad.out"
    tree = pathlib.Path(__file__).parent  # any directory; the binding refuses before the tree matters here
    res = sh(f'dw_load_bound "{tree}" "{log}"')
    assert res.returncode == 1


def test_the_rule_is_red_when_one_of_its_readings_is_removed(tmp_path):
    """The perturbation: a rule that stops reading a line shape turns the plants red."""
    text = LIB.read_text()
    # Each shape, with the wording a server change would break: one letter of it.
    # The loader's line and PackTest's recap name the same resource, so a perturbation
    # that leaves one standing proves nothing; they are broken together.
    shapes = {
        "the dropped resource, both its lines": [
            ("Failed to load ([a-z/ ]+) (${id})", "Failed to lod ([a-z/ ]+) (${id})"),
            ("INFO\\\\]: +- ", "INFO\\\\]: +\\\\* "),
        ],
        "the loader's line alone": [("Failed to load ([a-z/ ]+) (${id})", "Failed to lod ([a-z/ ]+) (${id})")],
        "a registry element": [("#^.*>> Errors in element", "#^.*>> Errors in elemnt")],
        "an unbound registry value": [("#^.*Unbound values in registry", "#^.*Unbound valuez in registry")],
        "the pack set": [("#^.*Failed to load vanilla datapack", "#^.*Failed to load vanila datapack")],
    }
    for label, edits in shapes.items():
        mutated = tmp_path / f"{label.replace(' ', '-').replace(',', '').replace(chr(39), '')}.sh"
        mutant = text
        for good, broken in edits:
            assert mutant.count(good) == 1, f"{label}: `{good}` must occur once in the rule"
            mutant = mutant.replace(good, broken)
        mutated.write_text(mutant)
        missing = 0
        for plant in plant_dirs():
            _, tuples = expect(plant)
            got = set(refusals(log_of(plant), mutated))
            missing += sum(1 for t in tuples if t not in got)
        whole = sum(len(refusals(f, mutated)) for f in FIXTURES.glob("*.out"))
        baseline = sum(len(refusals(f)) for f in FIXTURES.glob("*.out"))
        if label == "the loader's line alone":
            # Redundant with the recap by construction: standing alone it loses nothing.
            assert missing == 0 and whole == baseline
            continue
        assert missing > 0 or whole < baseline, f"removing {label} turned nothing red"
        print(f"perturbation `{label}`: {missing} expected refusal(s) lost, {baseline - whole} reading(s) lost in all")


def make_tree(root: pathlib.Path, files: dict[str, str]) -> pathlib.Path:
    for rel, body in files.items():
        f = root / rel
        f.parent.mkdir(parents=True, exist_ok=True)
        f.write_text(body)
    return root


LOADED = "[00:00:00] [main/INFO]: Loaded 7 advancements\n[00:00:00] [x/INFO]: Loaded 1 tests\n"


def test_the_binding_counts_what_the_tree_ships_by_kind(tmp_path):
    tree = make_tree(tmp_path / "t", {
        "datapack/data/c/function/a.mcfunction": "say a\n",
        "datapack/data/c/function/b.mcfunction": "say b\n",
        "datapack/data/c/tags/function/t.json": "{}",
        "datapack/data/minecraft/tags/function/tick.json": "{}",
        "packtest-datapack/data/c/test/x.mcfunction": "# @dummy\n",
        "creator-datapack/data/cr/function/c.mcfunction": "say c\n",
    })
    logfile = tmp_path / "run.out"
    logfile.write_text(LOADED)
    res = sh(f'dw_load_bound "{tree}" "{logfile}"')
    assert res.returncode == 0, res.stderr
    assert "bound to 6 shipped resource(s) of 3 kind(s)" in res.stdout
    assert "function 3, tags/function 2, test 1" in res.stdout
    assert "7 advancement(s) loaded and 1 of the 1 shipped test(s)" in res.stdout
    print(res.stdout.strip())


def test_a_trial_binds_to_the_packs_it_mounted_and_nothing_else(tmp_path):
    """`packtest-run.sh --trial <name>` mounts `datapack` and `trials/<name>`
    alone; the check enumerates those two and states them. The suite's own
    packs in the same tree are not counted, and a test the trial pack ships
    that the server did not load is still a refusal."""
    tree = make_tree(tmp_path / "t", {
        "datapack/data/c/function/a.mcfunction": "say a\n",
        "packtest-datapack/data/c/test/x.mcfunction": "# @dummy\n",
        "packtest-datapack/data/c/test/y.mcfunction": "# @dummy\n",
        "creator-datapack/data/cr/function/c.mcfunction": "say c\n",
        "trials/pour/data/dw_trial/test/pour.mcfunction": "# @dummy\n",
        "trials/pour/data/dw_trial/function/establish.mcfunction": "say e\n",
        "trials/other/data/dw_trial/test/other.mcfunction": "# @dummy\n",
    })
    logfile = tmp_path / "run.out"
    logfile.write_text(LOADED)
    res = sh(f'dw_load_bound "{tree}" "{logfile}" datapack trials/pour')
    assert res.returncode == 0, res.stderr
    assert "bound to 3 shipped resource(s) of 2 kind(s) in datapack trials/pour" in res.stdout
    assert "function 2, test 1" in res.stdout
    assert "1 of the 1 shipped test(s)" in res.stdout
    # The suite's default, over the same tree, binds the three suite packs.
    suite = sh(f'dw_load_bound "{tree}" "{logfile}"')
    assert "in datapack packtest-datapack creator-datapack" in suite.stdout
    assert suite.returncode == 1 and "ships 2 test file(s)" in suite.stderr
    # A trial pack the server loaded no test of is red.
    none = tmp_path / "none.out"
    none.write_text("[00:00:00] [main/INFO]: Loaded 7 advancements\n[00:00:00] [x/INFO]: Loaded 0 tests\n")
    red = sh(f'dw_load_check "{tree}" "{none}" datapack trials/pour')
    assert red.returncode == 1 and "ships 1 test file(s) and the server reports loading 0" in red.stderr
    print(res.stdout.strip())


@pytest.mark.parametrize(
    "files, log, reason",
    [
        ({}, LOADED, "ships no resource"),
        ({"datapack/data/c/function/.keep": ""}, "no loading report here\n", "never reports 'Loaded N advancements'"),
    ],
)
def test_a_binding_of_nothing_is_a_refusal(tmp_path, files, log, reason):
    tree = make_tree(tmp_path / "t", files)
    tree.mkdir(exist_ok=True)
    logfile = tmp_path / "run.out"
    logfile.write_text(log)
    res = sh(f'dw_load_bound "{tree}" "{logfile}"')
    assert res.returncode == 1 and reason in res.stderr, res.stderr


def test_a_kind_directory_holding_no_file_is_red(tmp_path):
    tree = make_tree(tmp_path / "t", {"datapack/data/c/function/a.mcfunction": "say a\n"})
    (tree / "datapack" / "data" / "c" / "advancement").mkdir()
    logfile = tmp_path / "run.out"
    logfile.write_text(LOADED)
    res = sh(f'dw_load_bound "{tree}" "{logfile}"')
    assert res.returncode == 1 and "holds no resource file: advancement" in res.stderr


def test_a_test_the_server_did_not_load_is_red(tmp_path):
    tree = make_tree(tmp_path / "t", {
        "packtest-datapack/data/c/test/a.mcfunction": "# @dummy\n",
        "packtest-datapack/data/c/test/b.mcfunction": "# @dummy\n",
    })
    logfile = tmp_path / "run.out"
    logfile.write_text(LOADED)  # loaded 1 tests
    res = sh(f'dw_load_bound "{tree}" "{logfile}"')
    assert res.returncode == 1 and "ships 2 test file(s)" in res.stderr


def test_the_check_names_each_refused_resource_and_is_green_on_a_clean_boot(tmp_path):
    tree = make_tree(tmp_path / "t", {
        "datapack/data/c/function/a.mcfunction": "say a\n",
        "packtest-datapack/data/c/test/a.mcfunction": "# @dummy\n",
    })
    clean = tmp_path / "clean.out"
    clean.write_text(LOADED)
    ok = sh(f'dw_load_check "{tree}" "{clean}"')
    assert ok.returncode == 0, ok.stderr

    bad = tmp_path / "bad.out"
    bad.write_text(
        LOADED
        + "[00:00:00] [main/INFO]: \x1b[0;31mFailed to load function c:a - Whilst parsing command on line 2: Unknown or incomplete command\x1b[0m\n"
    )
    res = sh(f'dw_load_check "{tree}" "{bad}"')
    assert res.returncode == 1
    assert "load check: REFUSED function c:a" in res.stderr
    assert "refused 1 resource(s)" in res.stderr


def test_the_runner_reads_every_ladder_through_the_rule():
    runner = (ROOT / "validation" / "packtest-run.sh").read_text()
    assert 'tools/lib/load-check.sh' in runner
    assert re.search(r'dw_load_check "\$build_dir" "\$runlog"', runner)
    # A run that did not end by itself has no complete log to judge.
    assert re.search(r'if \[ "\$verdict" -eq 0 \]; then\n  if ! dw_load_check', runner)
    # A trial is read over the two packs it mounted, the suite over its three.
    assert 'load_packs="datapack trials/$trial"' in runner
    assert 'dw_load_check "$build_dir" "$runlog" $load_packs' in runner
