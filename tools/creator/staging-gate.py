#!/usr/bin/env python3
"""The staging gate: refuse to stage a build for the owner while any past
finding's general form is not a live, binding check on THAT build.

## Why this exists, and why a green ladder does not discharge it

The standing obligation: a staged build is for CONTENT QC only, so every bug a
compiler or a test could catch is already fixed before anyone plays it.
`nobodys-cave-island` cost twenty-two rounds of finding MECHANICAL defects.
The reason the existing ladder cannot promise this is that most of those
findings were things **no check existed for at the time**. So
"everything is green" and "she will not find a mechanical bug" are different
claims, and only the first was measurable.

CLAUDE.md already carries the two rules that close the gap — *a finding is not
closed until its general form is a diagnostic*, and *audit the findings ledger
from round 1, never from the last round, before staging any build*. Neither was
enforced by anything. This is that enforcement.

**The question this tool asks is about COVERAGE, not about correctness.** It
re-runs nothing. For every finding ever reported, it asks: does a general-form
check exist, and does it BIND — non-zero — on the campaign about to be staged?

## Where the refusal belongs: on PRESENCE, not on absence

The rule this gate applies, stated once and applied everywhere below:

    A check binds where the object is. The absence of an OPTIONAL surface is a
    design choice, not a hole in the engine's coverage — a campaign that
    declares no gate, no wave, no mount has not skipped anything, it has used
    an optional surface not at all. A surface the DSL REQUIRES cannot be
    absent from a build that compiled at all, so every zero this gate can see
    is an optional surface. The refusal therefore belongs on the other side:
    **the class is present in this build and no check binds to it.**

This is not an accommodation for one campaign, it is what makes the gate a
general engine's gate. The ledger is a record of defects found on particular
campaigns; today's rows come from six of them, most from one. A creator's
first delve contains almost none of those object classes, and a gate whose
pass condition was "contain what the campaigns we happened to test contained"
would hold every new delve unstageable forever, for reasons about other
people's campaigns.

So `INAPPLICABLE` — a MEASURED zero of the class across the declared design —
does not refuse. It is counted in the headline in its own words, printed in
its own section, and carried into the admission token, because a pass that
could not exercise most of the ledger's classes must never read as coverage —
on a two-scene delve that is the majority of the rows. What still refuses is
`UNBOUND`: the objects are there and the check is inert over them.

## The ways a green has lied here, each with a real instance

Every verdict below names one of them, because a gate that folded them together
would be one more way.

- `NO-GENERAL-FORM` — the instance was fixed and the class left open. Island
  round 7's misplaced click was fixed in round 10 by moving one anchor; the
  general rule (`DW0489`, "the crosshair is a ray") landed **eleven rounds
  later** and on its first run found a second live instance the owner had by
  then hit herself.
- `MISSING-CHECK` — a general form is declared in this ledger but does not exist
  in the engine that built this tree: the building engine's registry does not
  hold the code (its `manifest.json` `dw_codes` — a tree compiled before the
  code landed was never judged by it, however green the source is now), or the
  code is gone from source, or has no test asserting it, or its artifact was
  never emitted. A ledger that names a
  check nobody maintains is a promise, not a proof. A probe over a stage
  document is MISSING-CHECK when the COMPILER read that document and this gate
  holds no parsed copy of it — format rot. It is **not** MISSING-CHECK merely
  because the document is absent: five of the eleven stage documents are
  optional, and a campaign that declares no edit script and no map-pipeline
  stage is not a campaign missing a document. Which of the two it is, is read
  off `manifest.json` `inputs` — the compiler's own record of what it read —
  and never off the filesystem, because a directory or an unreadable file
  standing where a document belongs is exactly what a broken campaign looks
  like. Such a campaign does not build, so it has no manifest to present.
- `UNBOUND` — the check exists and matched **zero objects** on this campaign,
  and the objects that could have carried the defect are there. The bot's
  combat floor gate examined zero enemies for nineteen island rounds because
  `floor_gate.covered`, `.not_covered` and `actors[]` were all empty at once
  and nothing counted them.
- `INAPPLICABLE` — the check matched zero objects **and** the class's own
  precondition measured zero: this campaign declares none of the objects the
  class needs. **Not a refusal**, per the rule above: the surface is optional
  and this campaign did not use it. A zero is put in this class only by a
  MEASUREMENT — a declared `applies_when`, or the binding probe's own shape
  where that probe counts the object class itself — and at least one of those
  two measurements must be taken over the CAMPAIGN SOURCE, the author's
  declared design, which no compiler or emission defect can rewrite. A zero
  neither of those reached, or one measured only in the build tree, stays
  `UNBOUND`, whose detail says in as many words that nobody looked.

Plus one the ledger's own shape can produce:

- `NO-SOURCE` — the named campaign has no DSL stage files. A campaign that
  cannot be measured is **never** a pass; the drowned-bell remake is in exactly
  this state today (`REMAKE.md`, no stage JSON), and a gate that shrugged at it
  would green-light the very build this directive was written for.

## What is deliberately NOT a red

The first is `INAPPLICABLE`, and it is not an exemption anybody grants — it is
the rule at the top of this file. The class measured zero across the declared
design, so the surface is optional and this campaign did not use it; a
required surface cannot be absent from a build that compiled. The remedy a
refusal would prescribe is "author content you did not want", which is not
coverage work at all. So these rows are counted in the headline in their own
words, listed in their own section, and named in the admission token: a pass
that could not exercise a class says so, per class, and the round summary
carries the list. `--strict` does not add them either — a flag that restored
"resemble the campaigns we happened to test" would just be the old rule under
a different name.

Then `docs/reference/playtest-methodology.md` rule 2's one escape, honoured
exactly and no wider: a finding may close with *"a declared, justified
reason none is possible"*. Such a row carries `disposition` of `no-machine-form`
(prose quality, a judgement no compiler can make) or `not-a-defect` (judged not
to be a defect at all), plus a `justification` this tool requires to be present
and substantive. Those rows do not fail the gate — they are printed in their own
section with their justification, and their COUNT is in the headline, because
rule 4 makes each one a standing risk item at every staging review. `--strict`
fails on them too, for a reviewer who wants the absolute floor.

**A pre-detail blockout is not stageable, and neither is a stand-in.** A
site-plan campaign whose geometry is still derived massing anywhere is refused
before any row is adjudicated, with or without `--strict`; `--stage-anyway`
overrides the refusal: the first time a player meets a campaign is its
finished first version, so a stand-in is never handed to one (spec-0098 §8).
The subject is refused when ANY of three unrelated instruments says so — the
campaign source places by site plan and carries no `detail-plan.json`; the
build's compiler-written manifest lists `site-plan.json` among its inputs and
no `detail-plan.json`; or the build's own `validation/blockout.json` — the
derivation's binding line and the places it massed — counts a place no piece
fills, names one, or is missing from a site-plan build. See `Subject.pre_detail`
and `Subject.stand_ins`.

**A premise no trial has held, or one a trial held red, is a proof refusal**
(spec-0147 §6, spec-0149 §9). A play a campaign states is one premise the build
counts and takes as true; the build's `validation/plays.json` lists each by id
and hash, its `validation/trial-plan.json` the key a verdict of its trial is
kept against, and the campaign's `.out/trial-ledger.json` (written by `delvec
trial`) the verdict of each play's last judged run. A premise is tried when the
ledger holds a green row at the plan's key, red when it holds a red one there,
untried otherwise (`premise_state`: the one comparison, the same one `delvec
trial` makes, held to it by an agreement test). This gate refuses a build that
holds an untried or a red premise, one reason per premise, in the place it
refuses a build not proven completable. `--stage-anyway` overrides each on its
own `OVERRODE` line and the token's `proven.premises` records the count of
each state with the digests of the record, the plan and the ledger it read. A build whose manifest lists the code set of the spec and holds
no readable record is refused too, never read as zero premises. `--coverage-only`
does not ask: it judges the ledger of findings alone.

**A look build is refused first, in one line** (spec-0151 §4): `delvec build
--look` runs no check, and its `manifest.json` says `look_only`. The refusal is
made before the pack statement, the ledger or any row is read, and
`--stage-anyway` overrides it on its own `OVERRODE` line (the playtest server
builds a look under that flag).

**A proven build's checks and craft reports are carried, and a report refuses
nothing** (spec-0151 §9, §10.9): the token's `proven.checks` records how many
checks the build's proof ledger (`<campaign>/.out/proof-ledger.json`) shows ran
and kept, `proven.craft` the count of `validation/craft-report.json`'s reports
by intent. A figure the files do not give for this manifest is `null` with its
reason. `--cold` is the release's question (spec-0151 §11): it refuses a build
whose ledger shows a kept check, no check, or is absent or another manifest's,
and a premise whose green trial row was measured on another manifest;
`--stage-anyway` overrides each on its own `OVERRODE` line.

**A campaign that took no reference pictures carries no design record**, and
the design-record rows measure it zero: the pictures are an optional step of
the design gate. Each row names its class by what the campaign source carries
of a record — `drill3-01` the approved set `design/README.md` names, the file
the design gate writes beside `design.json`; `drill3-03` `design.json` itself —
so a record lost from an approved set, or present and partial, is still judged.
A declared test level (spec-0122 §7.2) is one such campaign. The test-level
declaration stands only on a build compiled from it: a source and a build that
disagree about it — the source's `world.json` against the compiler's own
`manifest.json` `test_level` — are refused before any row is adjudicated, as a
build that is not of this source. See `test_level_refusal`.

The precondition may be a declared `applies_when`, or the binding probe's own
shape where that probe COUNTS THE OBJECT CLASS ITSELF: an identity-shaped
`dsl` predicate, or a campaign-source file glob with no `contains`, where the
file is the object and no stage document declares that a campaign has one. See
`probe_is_self_measuring`.

What the mechanism demands, and why the defect it exists to catch cannot
supply it. Both non-red readings of a zero rest on a measurement taken over
the CAMPAIGN SOURCE — the design its author declared, which no compiler,
emission or packaging defect can rewrite. `measures_campaign_source` is that
demand, and it is checked before that verdict is reached: a double zero
counted only in the BUILD tree (an `artifact` binding with an `out`
precondition, say) is a zero a defect can manufacture by dropping the
emission, so it stays `UNBOUND` and refuses. A build whose combat *went
missing* therefore fails at least one measurement: declared objects make the
binding non-zero (BOUND or UNBOUND), a declared precondition surface makes the
precondition non-zero (UNBOUND), a declared-but-unemitted combat artifact is
MISSING-CHECK, and a pair of build-side zeros is UNBOUND. No operator flag,
row field or disposition reaches that verdict.

That is all. There is no "skip", no "known-red", no threshold.
A finding whose general form was never built is a red, and an honest red list is
this tool's deliverable — never a reason to backfill a weak diagnostic so a row
goes green.

## Which direction it fails in

Both, and that is the point — a gate that can only fail in the direction that
never happens is decoration. Every verdict below is driven red and then green
again in `tools/tests/test_staging_gate.py`.

- The direction that **actually drifts** is a NEW finding arriving with no
  general form — a row appended after a playtest, `carrier: null`, no
  justification. That is `NO-GENERAL-FORM` and it reds the gate immediately.
  The gate is red **by default** for every new row: coverage must be argued for,
  never assumed.
- The direction that drifts **slowly** is an existing check rotting — deleted
  from source, losing its test, or its object class disappearing from the
  campaign. Those are `MISSING-CHECK` and `UNBOUND`.

## Usage

    python3 tools/creator/staging-gate.py --campaign <campaign-dir> --build <delvec-out-dir>
        [--ledger docs/playtest-findings.json] [--report out.md] [--json out.json]
        [--strict]

`--build` is the tree `delvec build` wrote. It is required: "binds on this
build" is a question about emitted artifacts, and a ledger checked against
source alone would be exactly the compile-time-only green rule 1 warns about.

`--report` and `--json` are REFUSED inside `--build`. This gate does not write
into the tree it measures — see *An instrument does not write into what it
measures* below. `<build>/staging-admission.json` is the one artifact that has
to live there and `--admit` may not rename it; and every artifact this gate
writes carries a marker, so no build-tree probe counts one wherever it sits or
whatever it is called. The count skipped is stated on every report.
The next `delvec build` into `--build` removes the token with the build it
admitted (`delvec::outdir::DERIVED`), so a rebuilt tree is admitted afresh.

Exit 0 = every class this build CONTAINS carries a live, binding check (plus
any justified exemptions, and the counted classes it contains none of).
Exit 1 = at least one present class does not — the build is NOT stageable.
Exit 2 = usage/IO error.

Deterministic, offline, Python 3 stdlib only.
"""

import argparse
import fnmatch
import hashlib
import importlib.util
import json
import pathlib
import re
import sys
import zipfile

REPO_ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO_ROOT / "tools"))

from lib import dwcatalog, generator_workspaces, horizon  # noqa: E402

DEFAULT_LEDGER = REPO_ROOT / "docs" / "playtest-findings.json"

# Verdicts, in report order. The reds are listed separately rather than as one
# "FAIL" because the remedy differs completely per class — build the check /
# fix the check / give the class back its check.
#
# Every red says the same thing in a different voice: an object of the class is
# THERE and nothing this build carries would catch the defect again. What is
# not here is `INAPPLICABLE` — a measured zero of the class across the declared
# design — because absence of an optional surface is a design choice and a
# required surface cannot be absent from a build that compiled.
RED_VERDICTS = (
    "NO-SOURCE",
    "NO-GENERAL-FORM",
    "MISSING-CHECK",
    "UNBOUND",
)
# Counted, never refused, and never silent. Reported in its own section and
# named row by row in the admission token, so a pass cannot be read as
# coverage. `--strict` does not add it: the only thing that would restore is
# "resemble the campaigns we happened to test".
NOT_A_GAP_VERDICTS = ("INAPPLICABLE",)
EXEMPT_VERDICTS = ("DECLARED-UNCOVERABLE",)
PASS_VERDICTS = ("BOUND",)

VALID_DISPOSITIONS = ("no-machine-form", "not-a-defect")
MIN_JUSTIFICATION = 24  # chars — a justification has to say something

# ---------------------------------------------------------------------------
# An instrument does not write into what it measures
# ---------------------------------------------------------------------------
#
# The report describes the ledger, so it prints the very strings the ledger's
# own probes search the build tree for. Written INSIDE `--build` — which is
# what the staging surface did — it became, from the second run onward, a file
# that satisfied the probe it was describing.
#
# Measured on one fixed tree with one variable moved both ways: a freshly built
# tree of 120 files reported 3 red; the same tree plus the gate's own report,
# 121 files, reported 4, the added row being the one whose probe globs `**` for
# a block id the report names while describing it; the report removed, 120
# files, 3 again. `grep -rl` for that string over the 121 files returned
# exactly the report.
#
# The consequence was not a wrong number, it was a moving one: the run that
# prints `N` and the run handed `--acknowledge-red N` disagreed by one, so the
# anti-habit guard on the override refused every time the documented sequence
# was followed. That guard is correct and is not touched. This is the other
# half.
#
# The repair is two rules, and they answer different questions.
#
# WHERE IT MAY BE WRITTEN. `--report` and `--json` are refused inside `--build`,
# at the flag, where the mistake is made. The admission token is the one gate
# artifact that MUST live there — `validation/staging-admission.sh` reads it out
# of the served tree — so it lives at exactly one name, and `--admit` may not
# put it anywhere else inside the tree.
#
# WHAT MAY BE COUNTED. Every artifact this gate writes carries the marker below
# in its first line, and no build-tree probe counts a file that carries it —
# whatever it is called, and however it got there. The refusal is why one should
# never be inside the tree; this is why a copied one still cannot move a count,
# which is the perturbation the repair has to survive.
ADMISSION_NAME = "staging-admission.json"
GATE_ARTIFACT_MARKER = "delvewright-staging-gate-artifact"
GATE_ARTIFACT_KEY = "_delvewright-staging-gate-artifact"
# Bytes of a candidate read while looking for the marker. Every artifact this
# gate writes carries it in the first line: the report opens with an HTML
# comment, and both JSON documents are written `sort_keys=True` with a key
# beginning `_`, which sorts before every other key either of them holds.
GATE_MARKER_WINDOW = 4096

# Sentinel for "this cache has not been filled yet", distinct from a cached
# `None` (which means "the build tree cannot answer").
_UNREAD = object()


# ---------------------------------------------------------------------------
# Reuse, never re-derive: the DW catalogue/source/test facts have one owner.
# ---------------------------------------------------------------------------


def _load_dw_checker():
    """Import `tools/ci/check-dw-codes.py` as a module (its name has a dash).

    That tool is the single authority on which DW codes exist in source and
    which are asserted by a test; which are documented is
    `tools/lib/dwcatalog.py`'s, the catalog's one reader. Re-implementing any of
    those here would be a second answer to a settled question — the
    private-copy defect CLAUDE.md names, one layer up.
    """
    path = REPO_ROOT / "tools" / "ci" / "check-dw-codes.py"
    spec = importlib.util.spec_from_file_location("dw_codes", path)
    if spec is None or spec.loader is None:
        raise RuntimeError(f"cannot load {path}")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


class Engine:
    """The engine facts a carrier's existence is decided against."""

    def __init__(self) -> None:
        dw = _load_dw_checker()
        self.dw_in_source = dw.source_codes()
        self.dw_tested = dw.tested_codes()
        self.dw_documented = dwcatalog.documented_codes(REPO_ROOT)
        self.dw_allowlisted = set(dw.ALLOWLIST)
        self._rust_text: str | None = None
        self._harness_text: str | None = None

    def _read_all(self, root: pathlib.Path, pattern: str) -> str:
        if not root.is_dir():
            return ""
        parts = []
        for p in sorted(root.rglob(pattern)):
            try:
                parts.append(p.read_text(encoding="utf-8", errors="replace"))
            except OSError:
                continue
        return "\n".join(parts)

    @property
    def rust_text(self) -> str:
        # Every generator workspace this engine tree holds is in scope
        # alongside `crates/`: the strongest general form of several findings
        # is a GENERATOR invariant (debris stacked on a tread, an unsupported
        # gravity floor), and those live with the generator that runs them.
        # The workspaces are discovered (`tools/lib/generator_workspaces.py`),
        # never named here. A campaign generator lives in the content
        # repository as a provenance record and gates nothing (ADR-0018 §6),
        # so an invariant only it carries is not carried here.
        if self._rust_text is None:
            text = self._read_all(REPO_ROOT / "crates", "*.rs")
            for ws in generator_workspaces.generator_workspaces(REPO_ROOT):
                text += self._read_all(REPO_ROOT / ws / "src", "*.rs")
            self._rust_text = text
        return self._rust_text

    @property
    def harness_text(self) -> str:
        if self._harness_text is None:
            root = REPO_ROOT / "harness"
            self._harness_text = self._read_all(root, "*.ts") + self._read_all(
                root, "*.js"
            )
        return self._harness_text

    def dw_exists(self, code: str, built: "BuildingEngine") -> tuple[bool, str]:
        """A DW carrier exists iff the engine that BUILT the tree carries it,
        and it is live in source, documented, AND asserted by a test.

        The first condition is the one that speaks about this build: a code the
        repository has gained since the tree was compiled is a rule this tree
        was never judged by, so a row it carries is not covered here however
        green the source is. The other three are the code's standing in the
        tree this gate reads. Documented-but-absent is a stale promise; live
        but untested is a rule nothing exercises — either way the row's proof is
        not one this build carries."""
        if built.codes is None:
            return False, built.why
        if code not in built.codes:
            return False, (
                f"{code} is not carried by the engine that built this tree "
                f"({built.label}): its manifest.json `dw_codes` lists "
                f"{len(built.codes)} code(s) and not {code} — that engine predates "
                f"{code}; rebuild with an engine that carries it"
            )
        if code not in self.dw_in_source:
            return False, f"{code} is not declared anywhere in crates/**/*.rs"
        if code not in self.dw_documented:
            return False, (
                f"{code} has no diagnostics-catalog row (docs/reference/<crate>/<module>.md, "
                "the page of the module declaring it)"
            )
        if code not in self.dw_tested and code not in self.dw_allowlisted:
            return False, f"{code} is asserted by no test (check-dw-codes coverage gate)"
        return True, ""


class BuildingEngine:
    """The engine that compiled a build tree, as the tree itself states it.

    `manifest.json` `dw_codes` is written by `emit::emit_manifest` from the
    building binary's own DW registry, beside its `delvec_version`. The version
    alone cannot answer which codes the engine carried — every unreleased
    revision states the same one — so the tree states the set. `codes` is
    `None` when the tree cannot say (no manifest, unreadable, no list), and
    `why` then names which; every caller fails closed on it.
    """

    def __init__(self, build: pathlib.Path) -> None:
        self.codes: frozenset[str] | None = None
        self.version: str | None = None
        self.why = ""
        m = build / "manifest.json"
        if not m.is_file():
            self.why = (
                "the build tree has no manifest.json, so nothing says which engine "
                "built it or which DW codes that engine carries"
            )
            return
        try:
            doc = json.loads(m.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError) as e:
            self.why = f"the build's manifest.json cannot be read ({e})"
            return
        if not isinstance(doc, dict):
            self.why = "the build's manifest.json is not an object"
            return
        v = doc.get("delvec_version")
        self.version = v if isinstance(v, str) else None
        codes = doc.get("dw_codes")
        if not (isinstance(codes, list) and codes and all(isinstance(c, str) for c in codes)):
            self.why = (
                f"the build's manifest.json does not state `dw_codes`, the DW codes "
                f"the engine that built it carries ({self.label}) — that engine "
                "predates the record; rebuild with an engine that writes it"
            )
            return
        self.codes = frozenset(codes)

    @property
    def label(self) -> str:
        return f"delvec {self.version}" if self.version else "an engine stating no delvec_version"


# ---------------------------------------------------------------------------
# The build + campaign under test
# ---------------------------------------------------------------------------


class Subject:
    """The campaign source and the build tree the gate is asked about."""

    STAGE_FILES = (
        "world.json",
        "npcs.json",
        "classes.json",
        "quest-plan.json",
        "quests.json",
        "dialogue.json",
        "world-edits.json",
        # The map-pipeline stage documents (spec-0049/spec-0050). Probes may
        # quantify over them, and the pre-detail determination reads them.
        "geometry-brief.json",
        "layout-graph.json",
        "site-plan.json",
        "detail-plan.json",
        # The design record (spec-0061). Held here so the gate holds a parsed
        # copy of every document the compiler reads: without it, a campaign
        # carrying one reds `MISSING-CHECK` as format rot rather than being
        # judged on what it says.
        "design.json",
    )

    def __init__(self, campaign: pathlib.Path, build: pathlib.Path) -> None:
        self.campaign = campaign
        self.build = build
        self.name = campaign.name
        self.stages: dict[str, object] = {}
        self.stage_versions: dict[str, str] = {}
        self.parse_errors: list[str] = []
        self._manifest_inputs: object = _UNREAD
        self._building_engine: BuildingEngine | None = None
        for fname in self.STAGE_FILES:
            p = campaign / fname
            if not p.is_file():
                continue
            try:
                doc = json.loads(p.read_text(encoding="utf-8"))
            except (OSError, json.JSONDecodeError) as e:
                self.parse_errors.append(f"{fname}: {e}")
                continue
            self.stages[fname] = doc
            if isinstance(doc, dict) and isinstance(doc.get("dsl_version"), str):
                self.stage_versions[fname] = doc["dsl_version"]

    @property
    def has_source(self) -> bool:
        return bool(self.stages)

    @property
    def test_level_declared(self) -> bool:
        """Does the campaign SOURCE declare itself a test level
        (`world.json` `content.test_level: true`)?"""
        world = self.stages.get("world.json")
        content = world.get("content") if isinstance(world, dict) else None
        return isinstance(content, dict) and content.get("test_level") is True

    @property
    def manifest_test_level(self) -> bool | None:
        """Does the BUILD's manifest say it was compiled from a test-level
        declaration? `None` = the build tree cannot answer (no manifest, or an
        unreadable one); an absent key is `False`, which is what the compiler
        writes for a campaign that declares none."""
        m = self.build / "manifest.json"
        try:
            doc = json.loads(m.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError):
            return None
        if not isinstance(doc, dict):
            return None
        return doc.get("test_level") is True

    @property
    def building_engine(self) -> BuildingEngine:
        """The engine that built this tree — the one a `dw` carrier is judged
        against (`Engine.dw_exists`)."""
        if self._building_engine is None:
            self._building_engine = BuildingEngine(self.build)
        return self._building_engine

    @property
    def manifest_inputs(self) -> dict | None:
        """The stage documents the COMPILER read to build this tree, by name.

        `manifest.json` `inputs` is written by `emit::emit_manifest` from the
        byte map `load::load_campaign_dir` filled, hashed per document — so it
        is the compiler's own testimony about which documents this world was
        compiled from, not a restatement of what is on disk now. It is the one
        authority for that question; `pre_detail` and the `dsl` probe both ask
        it, and neither re-derives it.

        `None` = the build tree cannot answer (no manifest, unreadable, or no
        `inputs` object). Every caller must fail closed on `None`: "the
        compiler did not read such a document" and "I cannot tell what the
        compiler read" are the two facts this whole tool exists to keep apart.
        """
        if self._manifest_inputs is _UNREAD:
            self._manifest_inputs = None
            m = self.build / "manifest.json"
            if m.is_file():
                try:
                    inputs = json.loads(m.read_text(encoding="utf-8")).get("inputs")
                except (OSError, json.JSONDecodeError):
                    inputs = None
                if isinstance(inputs, dict):
                    self._manifest_inputs = inputs
        return self._manifest_inputs

    @property
    def pre_detail(self) -> bool:
        """Is this subject a pre-detail blockout — a site-plan campaign whose
        only geometry is the derived massing (spec-0049)? Such a subject is not
        stageable: `main` refuses it before any row is adjudicated.

        Measured from the object twice, by instruments with unrelated failure
        modes, and EITHER one saying so is a blockout (fail closed — the answer
        refuses, so a disagreement refuses):

        - the campaign SOURCE places by site plan (`site-plan.json` is a stage
          document; DW0839 makes the two placement authorities exclusive) and
          carries no detail-plan document;
        - the BUILD's own manifest — written by the compiler, not by whoever
          runs this gate — lists `site-plan.json` among the inputs the world
          was compiled from, and no `detail-plan.json`. A build taken before
          the campaign was detailed is a blockout whatever the source now says.
        """
        if "site-plan.json" in self.stages and not (
            self.campaign / "detail-plan.json"
        ).is_file():
            return True
        inputs = self.manifest_inputs
        if (
            inputs is not None
            and "site-plan.json" in inputs
            and "detail-plan.json" not in inputs
        ):
            return True
        return bool(self.stand_ins)

    @property
    def stand_ins(self) -> list[str]:
        """**The places this build still stands a stand-in in** (spec-0098 §8),
        read off the build's own `validation/blockout.json` — the derivation's
        binding line and the names it massed. Empty for a build that is not a
        site-plan build, and for one whose every place a piece fills.

        Fail closed: a site-plan build with no record, an unreadable one, or one
        whose line counts a different number of massed places than it names is
        answered with a sentence saying so rather than with an empty list. The
        count is read from the LINE — the derivation's own statement — so a
        record that names nobody while its line counts one is still refused.
        """
        inputs = self.manifest_inputs
        site_plan_build = "site-plan.json" in self.stages or (
            inputs is not None and "site-plan.json" in inputs
        )
        if not site_plan_build:
            return []
        rec = self.build / "validation" / "blockout.json"
        try:
            doc = json.loads(rec.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError):
            return [
                "(the build carries no readable `validation/blockout.json`, so what its "
                "derivation massed is unknown)"
            ]
        line = doc.get("line") if isinstance(doc, dict) else None
        named = doc.get("massed") if isinstance(doc, dict) else None
        m = re.search(r"so (\d+) massed by the derivation", line or "")
        if m is None or not isinstance(named, list):
            return ["(the build's `validation/blockout.json` states no binding line to read)"]
        counted = int(m.group(1))
        if counted != len(named):
            return [
                f"(the binding line counts {counted} place(s) massed by the derivation and "
                f"the record names {len(named)})"
            ]
        return [f"`{n}`" for n in named]

    def blockout_witness(self) -> str:
        """Which instrument named this subject a blockout, in words."""
        said = []
        if "site-plan.json" in self.stages and not (
            self.campaign / "detail-plan.json"
        ).is_file():
            said.append("the campaign places by `site-plan.json` and has no `detail-plan.json`")
        inputs = self.manifest_inputs
        if inputs is not None and "site-plan.json" in inputs and "detail-plan.json" not in inputs:
            said.append(
                "the build's manifest was compiled from `site-plan.json` and no "
                "`detail-plan.json`"
            )
        stand_ins = self.stand_ins
        if stand_ins:
            said.append(
                "the build's derivation still stands a stand-in in "
                f"{len(stand_ins)} place(s) no piece fills: {', '.join(stand_ins)} — a "
                "stand-in never ships"
            )
        return "; ".join(said)

    def artifact(self, rel: str) -> object | None:
        p = self.build / "validation" / rel
        if not p.is_file():
            return None
        try:
            return json.loads(p.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError):
            return None

    def artifact_exists(self, rel: str) -> bool:
        return (self.build / "validation" / rel).is_file()


def test_level_refusal(subj: Subject) -> str | None:
    """Why a subject's test-level declaration does not stand, or `None`.

    A test level carries no design record (spec-0122 §7.2), and the
    design-record rows measure it zero as they measure every campaign carrying
    none. The declaration still stands only on a build compiled from it: the
    compiler's own `manifest.json` carries `test_level: true`, and a source and
    a build that disagree, in either direction, are a build that is not of this
    source.

    A subject declaring nothing, in source or build, is `None`.
    """
    declared = subj.test_level_declared
    carried = subj.manifest_test_level
    if not declared and carried is not True:
        return None
    if carried is None:
        return (
            f"`{subj.name}` declares itself a test level and the build carries no "
            "readable `manifest.json`, so whether it was compiled from that "
            "declaration is unknown"
        )
    if declared != carried:
        said = "declares" if declared else "does not declare"
        built = "was" if carried else "was not"
        return (
            f"`{subj.name}`'s `world.json` {said} `test_level: true` and the build "
            f"{built} compiled from one (`manifest.json` `test_level`): the build "
            "is not of this source. Rebuild it from the campaign as it stands"
        )
    return None


# ---------------------------------------------------------------------------
# Binding probes — "how many objects of the class this check quantifies over
# does THIS campaign actually contain"
# ---------------------------------------------------------------------------


def manifest_look_only(build: pathlib.Path) -> bool:
    """Does the BUILD's manifest say it is a look build (`delvec build --look`:
    no check ran, no validation file was written)? An absent key is `False`,
    which is what the compiler writes for a build whose checks ran; a manifest
    that cannot be read is refused by every row that needs it, so it answers
    `False` here."""
    try:
        doc = json.loads((build / "manifest.json").read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        return False
    return isinstance(doc, dict) and doc.get("look_only") is True


def look_only_refusal(build: pathlib.Path) -> str | None:
    """Why a look build is not stageable, or `None` for a build whose checks ran.

    `delvec build --look` writes the player tree and runs no check: nothing
    validated the build, no proof ran over the world, and no file of the
    validation tree exists for a row of the ledger to read. Its `manifest.json`
    says so (`look_only: true`), and the build is refused here, first and in
    one line, before anything else is read — a look is for a person to walk
    through, labelled unproven, and `--stage-anyway` is how one is served."""
    if not manifest_look_only(build):
        return None
    return (
        f"`{build.name}` is a look build (`manifest.json` `look_only`): `delvec build --look` "
        "ran no check, so nothing about this tree is proven; build it with `delvec build` and stage that build."
    )


def _iter_nodes(node):
    """Every dict anywhere in a JSON document, in document order."""
    if isinstance(node, dict):
        yield node
        for v in node.values():
            yield from _iter_nodes(v)
    elif isinstance(node, list):
        for v in node:
            yield from _iter_nodes(v)


# Every clause a `dsl` predicate may carry. Enumerated because an unrecognised
# key is SILENTLY TRUE here — `{"pfefix": {...}}` matches every node in the
# document, which is the widest possible population wearing the narrowest
# possible spelling. `load_ledger` refuses a key outside this set, so a typo is
# a loud ledger defect on every campaign rather than a probe that quietly
# stopped selecting anything.
PREDICATE_CLAUSES = ("eq", "in", "not_in", "prefix", "has", "has_any", "any_of")

# The clauses that only EXCLUDE. A predicate made of nothing else names its
# population by what it is not — every node in the document but a few — so
# `load_ledger` refuses one standing alone, in a row or in an `any_of` arm.
EXCLUDING_CLAUSES = ("not_in",)


# A field the DSL spells in more than one way is read through the ONE rule the
# compiler's consumers share, never compared as the raw JSON value: `horizon`
# is `"ocean"` or `{"base": "ocean"}`, the same variant. A raw comparison read
# the object form as absent and reported the class inapplicable.
_FOLDED_FIELDS = {"horizon": horizon.base_of}


def _field(node: dict, field: str):
    fold = _FOLDED_FIELDS.get(field)
    return fold(node.get(field)) if fold else node.get(field)


def _matches(node: dict, pred: dict) -> bool:
    for field, want in (pred.get("eq") or {}).items():
        if _field(node, field) != want:
            return False
    for field, wants in (pred.get("in") or {}).items():
        if _field(node, field) not in wants:
            return False
    # The complement of `in`, read the same way: an absent field is None, so
    # `not_in {salvos: [1]}` keeps a node that omits `salvos` (the DSL's
    # default) and drops one that declares exactly 1. It lets a row exclude the
    # one variant that cannot carry its class without restating the range of
    # values the engine admits — that range belongs to the diagnostic that
    # enforces it, not to the ledger.
    for field, unwanted in (pred.get("not_in") or {}).items():
        if _field(node, field) in unwanted:
            return False
    for field, want in (pred.get("prefix") or {}).items():
        val = node.get(field)
        if not isinstance(val, str) or not val.startswith(want):
            return False
    for field in pred.get("has") or []:
        if field not in node:
            return False
    any_field = pred.get("has_any") or []
    if any_field and not any(f in node for f in any_field):
        return False
    # A DISJUNCTION OF PREDICATES, which is a different question from
    # `has_any`'s disjunction of field names. It exists because a general form
    # can name a population the DSL spells in more than one way, and a language
    # that can only AND forces such a row to quantify over a wider class than
    # its own general form is about — the shape this clause was added to
    # repair. A general form that says *a wave the party must kill OR a
    # hostile it turns loose on them* names one class: the compiler reads a `kill`
    # objective, an `unleash-actor` effect and an `ambushes[]` entry (sugar
    # that expands to the second) as members of one class; a checker reads a
    # document the way its consumer reads it, so the predicate has to be able
    # to say so. Every arm is ANDed with the rest of the clauses, and an EMPTY
    # arm list names nothing rather than everything.
    alts = pred.get("any_of")
    if alts is not None and not any(_matches(node, alt) for alt in alts):
        return False
    return True


def _identity_shaped(pred: dict) -> bool:
    """Does this predicate select its objects by IDENTITY — `eq`/`in`/`prefix`,
    with `not_in` excluding values of them — rather than by a DECLARATION carried on objects that exist anyway?

    The distinction is `probe_is_self_measuring`'s, and it is stated once here
    so the disjunction cannot become a way around it: a disjunction is identity
    shaped only when every arm is, and an arm list that is empty selects
    nothing at all, which is a probe that has gone quiet rather than a class
    that measured zero.
    """
    if not pred:
        return False
    if pred.get("has") or pred.get("has_any"):
        return False
    alts = pred.get("any_of")
    if alts is not None and (not alts or not all(_identity_shaped(a) for a in alts)):
        return False
    return True


def _spell(value) -> str:
    """A predicate value as the document spells it: `true`, not Python's `True`."""
    return json.dumps(value) if isinstance(value, bool) else str(value)


def describe(pred: dict) -> str:
    """Name the object class a predicate picks out, so a binding count reads as
    a fact about the campaign rather than as "0 nodes"."""
    bits = []
    for field, want in (pred.get("eq") or {}).items():
        # `eq` against JSON null names an optional field the node does not
        # carry: `_matches` reads an absent field as None, which is also what
        # the DSL's `Option` fields deserialize an explicit null to. Printed as
        # a word, never as Python's spelling of it.
        bits.append(f"{field}:absent" if want is None else f"{field}={want}")
    for field, wants in (pred.get("in") or {}).items():
        bits.append(f"{field}∈{{{','.join(map(_spell, wants))}}}")
    for field, unwanted in (pred.get("not_in") or {}).items():
        bits.append(f"{field}∉{{{','.join(map(_spell, unwanted))}}}")
    for field, want in (pred.get("prefix") or {}).items():
        bits.append(f"{field}~{want}*")
    for field in pred.get("has") or []:
        bits.append(f"{field}:declared")
    if pred.get("has_any"):
        bits.append("any of " + "/".join(pred["has_any"]))
    alts = pred.get("any_of")
    if alts is not None:
        bits.append("one of " + ", ".join(describe(a) for a in alts) if alts else "nothing")
    return "[" + ", ".join(bits) + "]" if bits else "[any node]"


def _dig(doc, dotted: str):
    cur = doc
    for seg in dotted.split("."):
        if isinstance(cur, dict) and seg in cur:
            cur = cur[seg]
        else:
            return None
    return cur


def _absent_stage_docs(files: list, pred: dict, subj: Subject) -> tuple[int | None, str]:
    """Every stage document a `dsl` probe names is absent from this campaign.
    Is that "I could not look", or is it "this campaign declares none"?

    Both readings are live, and telling them apart is this tool's whole job.
    Six of the twelve stage documents are OPTIONAL (`compiler::load`:
    `world-edits.json`, the four map-pipeline documents and `design.json`), so a campaign
    that ships none of them is not a campaign missing a document — it is a
    campaign that declares no such stage. A probe over `world-edits.json` on
    such a campaign was reading `MISSING-CHECK`: the ledger names a check the
    engine has, the campaign simply has nothing for it to quantify over, and
    the gate could not say so because it had no way to distinguish that from a
    document it failed to read.

    **The compiler answers it, and nothing else may.** `manifest.json` `inputs`
    is written by the compiler from the bytes it actually read, hashed per
    document. So:

    - a document the compiler read is IN `inputs`. If it is nonetheless not in
      `subj.stages`, this gate could not parse what the compiler could — that
      is format rot and stays `None` (MISSING-CHECK), a refusal this probe did
      not previously have at all;
    - a document in NO build's `inputs` was never read, and the campaign
      compiled without it. That is a measured zero.

    **What the defect cannot supply.** The defect this gate exists to catch is
    *nobody measured*, and it cannot present this fact:

    - a campaign that DOES declare the document has it hashed into `inputs`
      (pinned by `crates/delvec/tests/it/edit.rs`: "the stage-7 script is a
      hashed build input"), so it can never take this branch;
    - a campaign whose document is present but broken — a directory in its
      place, unreadable, non-UTF-8, malformed — does not build at all:
      `load::optional` treats ONLY `NotFound` as absent, by a rule that file
      states was written for exactly this class of silent wrong build. No
      build tree, no manifest, and `--build` is mandatory;
    - a build tree that cannot say what the compiler read keeps `None`.

    And the zero this returns is **not an exemption**. It is handed to the same
    unchanged adjudication as any other zero: the counted INAPPLICABLE. No
    verdict, flag, row field or disposition is added anywhere.
    """
    inputs = subj.manifest_inputs
    if inputs is None:
        return None, (
            f"none of {files} present in {subj.name}, and this build's "
            "manifest.json cannot say which documents the compiler read"
        )
    read_by_compiler = [f for f in files if f in inputs]
    if read_by_compiler:
        return None, (
            f"the compiler compiled this world from {read_by_compiler}, and "
            f"this gate holds no parsed copy — {'; '.join(subj.parse_errors) or 'unreadable'}"
        )
    return 0, (
        f"0 × {describe(pred)} — the compiler compiled this world from "
        f"{len(inputs)} stage document(s) and none of {files} was among them "
        "(manifest.json inputs), so this campaign declares no such stage"
    )


def is_gate_artifact(p: pathlib.Path) -> bool:
    """Did this gate write this file?

    Asked of the bytes, never of the path: the defect being closed is a gate
    artifact standing inside the tree the gate measures, and the shape it took
    was a REPORT, whose name the caller chooses. A rule keyed to the admission
    token's name would have skipped the one artifact that was never the
    problem. Only the first [`GATE_MARKER_WINDOW`] bytes are read, which is
    where every artifact written below carries the marker, so this costs a
    header read per candidate rather than a second pass over the tree.
    """
    try:
        with p.open("rb") as fh:
            head = fh.read(GATE_MARKER_WINDOW)
    except OSError:
        return False
    return GATE_ARTIFACT_MARKER.encode() in head


def glob_paths(root: pathlib.Path, pattern: str):
    """Every path under `root` whose root-relative posix name matches `pattern`.

    ONE matcher, shared by the counting probe and by the self-measuring test
    below, so the two can never disagree about which paths a glob picks out —
    a second private copy of the rule is how "zero files" and "zero objects of
    the class" quietly become answers to different questions.
    """
    if not root.is_dir():
        return
    for p in sorted(root.rglob("*")):
        if fnmatch.fnmatch(p.relative_to(root).as_posix(), pattern):
            yield p


def probe(binding: dict, subj: Subject) -> tuple[int | None, str]:
    """Return (count, detail). `None` means the probe could not run at all —
    reported as MISSING-CHECK, never silently as zero: "I could not look" and
    "I looked and found nothing" are different facts (rule 1's whole lesson)."""
    kind = binding.get("kind")

    if kind == "dsl":
        files = binding.get("files") or list(subj.stages)
        pred = binding.get("match") or {}
        n = 0
        seen_any_file = False
        for f in files:
            doc = subj.stages.get(f)
            if doc is None:
                continue
            seen_any_file = True
            n += sum(1 for node in _iter_nodes(doc) if _matches(node, pred))
        if not seen_any_file:
            return _absent_stage_docs(files, pred, subj)
        return n, f"{n} × {describe(pred)} in {', '.join(files)}"

    if kind == "artifact":
        rel = binding["file"]
        doc = subj.artifact(rel)
        if doc is None:
            return None, f"validation/{rel} was not emitted by this build"
        val = _dig(doc, binding["path"])
        if val is None:
            return None, f"validation/{rel}: no key `{binding['path']}`"
        if isinstance(val, bool):
            return None, f"validation/{rel}:{binding['path']} is a bool, not a count"
        if isinstance(val, list):
            return len(val), f"validation/{rel}:{binding['path']} = {len(val)} entries"
        if isinstance(val, (int, float)):
            return int(val), f"validation/{rel}:{binding['path']} = {int(val)}"
        return None, f"validation/{rel}:{binding['path']} is not countable"

    if kind in ("out", "campaign"):
        # `out` counts in the BUILD tree, `campaign` in the campaign source
        # tree — some checks (the storybook marker) act on files the compiler
        # reads rather than files it writes.
        root = subj.build if kind == "out" else subj.campaign
        pattern = binding["glob"]
        contains = binding.get("contains")
        rx = re.compile(contains) if contains else None
        hits = 0
        matched = 0
        # The gate's own artifacts are not evidence about the build. Recognised
        # by the marker they carry rather than by where they sit, so a report
        # copied into the tree by hand is skipped exactly as the token is. The
        # number skipped is reported, never silent.
        skipped = 0
        for p in glob_paths(root, pattern):
            if not p.is_file():
                continue
            if kind == "out" and is_gate_artifact(p):
                skipped += 1
                continue
            matched += 1
            if rx is None:
                hits += 1
                continue
            try:
                if rx.search(p.read_text(encoding="utf-8", errors="replace")):
                    hits += 1
            except OSError:
                continue
        detail = f"{hits} file(s) under {pattern}"
        if rx is not None:
            detail += f" matching /{contains}/ (of {matched} candidates)"
        if skipped:
            detail += f", {skipped} gate artifact(s) excluded"
        return hits, detail

    return None, f"unknown binding kind `{kind}`"


def probe_is_self_measuring(binding: dict, subj: Subject) -> bool:
    """Does a zero from this probe answer the precondition question by itself?

    The question is about **what the probe counts**, never about which kind of
    probe it is. The two kinds of zero (see `adjudicate`) differ in one thing:
    whether an object exists ONE STEP BEHIND the probe's population that a
    precondition probe could still have found.

    - A `dsl` predicate selecting objects purely by IDENTITY — `eq`/`in`/
      `prefix`, nothing else, or an `any_of` every arm of which is one of those
      — counts the object class itself, so its zero is the class measuring zero
      across the declared design. Nothing is left behind it to find.
      `_identity_shaped` is that rule, stated once: a disjunction inherits the
      shape of its arms, and an empty arm list is a probe that selects nothing
      rather than a class that measured zero.
    - A `campaign` glob with no `contains` counts files in the campaign
      SOURCE — the tree the author writes — and for such a class the file IS
      the object. No stage document declares that a campaign has a storybook,
      so there is no declaration standing behind `README*.md` for an
      `applies_when` to count; a row asked for one could only name its own
      binding, which `load_ledger` refuses outright as an exemption a row
      grants itself. This branch is that refusal's other half: the probe was
      already self-measuring and the recogniser was keyed to `dsl`.
    - A `contains` glob is the opposite shape and stays ambiguous: it counts a
      DECLARATION inside carriers that exist, so zero hits over N candidates is
      exactly the island's floor gate (the carriers were there; `tier` was
      not). Same for `has`/`has_any` predicates, and for `artifact`/`out`
      probes, which count derived output one step from a declaration. For
      those, which kind of zero it is must be measured by `applies_when`,
      never inferred.

    **What this recogniser can and cannot buy, stated as its bound.** It names
    a zero; it never excuses one. A self-measuring zero is `INAPPLICABLE` —
    counted, in the admission token, in the round summary as a class the
    owner is not protected from — exactly as a declared `applies_when`
    measuring zero already was. So the whole effect of recognising a shape
    here is whether the report says the class was measured or says nobody
    looked.

    What the recogniser deliberately does not reach is the ambiguous shapes
    below: a `has`/`has_any` predicate, a `contains` glob, an `artifact` or
    `out` probe. Those stay `UNBOUND` with "never measured", which is the
    demand that the ROW declare an `applies_when`. What each clause still
    refuses is in `tools/tests/test_staging_gate.py`, driven in both
    directions per clause.

    Fail closed on the `is_file()` trap: a directory, or a broken symlink,
    standing where the file class belongs answers an honest `False` to
    `is_file()`, and the probe would then report a zero that is a wrong
    measurement rather than a measured zero. Any non-file path matching the
    glob withdraws the self-measuring claim, and the row goes back to
    `UNBOUND`.
    """
    kind = binding.get("kind")
    if kind == "dsl":
        return _identity_shaped(binding.get("match") or {})
    if kind == "campaign" and not binding.get("contains"):
        return all(p.is_file() for p in glob_paths(subj.campaign, binding["glob"]))
    return False


def measures_campaign_source(probe_spec: dict | None) -> bool:
    """Does this probe count over the campaign SOURCE — the author's declared
    design — rather than over the build tree?

    This is the property `INAPPLICABLE` is secured by, and the reason it is
    not an opt-out a defect can supply. A `dsl` predicate
    reads the stage documents the author wrote; a `campaign` glob reads the
    campaign directory. Nothing a compiler, emitter or packaging step does can
    move either number: to make a class measure zero there you have to not
    declare it, which is the design choice the whole rule is about.

    `artifact` and `out` probes count DERIVED output. Their zero is the one a
    defect manufactures — stop emitting the ledger, stop writing the function,
    and the class "disappears" from a build whose campaign still declares it.
    So a zero measured only in the build tree buys nothing here: `adjudicate`
    requires at least one of the binding and the precondition to have been
    counted over the source before it will call a zero a measured absence, and
    a pair of build-side zeros stays `UNBOUND`.
    """
    if not isinstance(probe_spec, dict):
        return False
    return probe_spec.get("kind") in ("dsl", "campaign")


def _absence_is_declared(binding: dict, applies_when: dict | None) -> bool:
    """Is this row's double zero a fact about the DESIGN, or only about output?

    A zero the author chose (they declared no wave) and a zero a defect made
    (the wave machinery stopped emitting) look identical in the build tree. So
    a measured absence has to be anchored in at least one count taken over the
    campaign source. Binding or precondition, either will do — the binding
    being source-shaped already proves the class is undeclared, and a
    source-shaped precondition proves the surface the class needs is.

    Zero live ledger rows fail this today: every one of the 94 measures at
    least one side over the source. It binds against the row nobody has
    written yet — an `artifact` or `out` binding paired with an `artifact` or
    `out` precondition — and it is driven both ways from fixtures in
    `tools/tests/test_staging_gate.py`.
    """
    return measures_campaign_source(binding) or measures_campaign_source(applies_when)


# ---------------------------------------------------------------------------
# Carrier existence
# ---------------------------------------------------------------------------


def carrier_exists(carrier: dict, eng: Engine, subj: Subject) -> tuple[bool, str]:
    kind = carrier.get("kind")
    if kind == "dw":
        # One code, or a list when the class the binding counts is judged by
        # one rule per member kind. Every code must exist: a list is carried
        # only while every member of it is, so losing any check reds the row
        # on a campaign whose binding counts that member.
        codes = dw_codes(carrier)
        if not codes:
            return False, "a `dw` carrier names no code"
        for code in codes:
            ok, why = eng.dw_exists(code, subj.building_engine)
            if not ok:
                return False, why
        return True, ""
    if kind == "packtest":
        name = carrier["template"]
        if name not in eng.rust_text:
            return False, f"no emitter in crates/ mentions PackTest template `{name}`"
        return True, ""
    if kind == "harness":
        needle = carrier["symbol"]
        if needle not in eng.harness_text:
            return False, f"no harness source mentions `{needle}`"
        return True, ""
    if kind == "invariant":
        # A named Rust test. The strongest general form is often not a
        # diagnostic at all but an emission invariant that makes the defect
        # unrepresentable (CLAUDE.md debug doctrine ranks a tooling default
        # ABOVE a docs line for exactly this reason). A test that no longer
        # exists is a promise nobody keeps, so the name is checked, not assumed.
        name = carrier["test"]
        if not re.search(rf"\bfn\s+{re.escape(name)}\s*\(", eng.rust_text):
            return False, f"no `fn {name}(` anywhere in crates/ or a generator workspace"
        return True, ""
    if kind == "tool":
        # A check script, named relative to `tools/` and therefore carrying the
        # home directory of the reader it is for (`ci/…`, `creator/…`). Same rule
        # as every other carrier: named, not assumed. A ledger row pointing at a
        # tool nobody kept is a promise.
        p = REPO_ROOT / "tools" / carrier["script"]
        if not p.is_file():
            return False, f"tools/{carrier['script']} does not exist"
        return True, ""
    if kind == "artifact":
        rel = carrier["file"]
        if not subj.artifact_exists(rel):
            return False, f"this build emitted no validation/{rel}"
        return True, ""
    return False, f"unknown carrier kind `{kind}`"


def dw_codes(carrier: dict) -> list[str]:
    """A `dw` carrier's `code`, which is one code or a list of them."""
    code = carrier.get("code")
    if isinstance(code, str):
        return [code]
    if isinstance(code, list) and all(isinstance(c, str) for c in code):
        return list(code)
    return []


def carrier_label(carrier: dict | None) -> str:
    if carrier is None:
        return "—"
    kind = carrier.get("kind")
    if kind == "dw":
        return " + ".join(dw_codes(carrier)) or "—"
    if kind == "packtest":
        return f"PackTest `{carrier['template']}`"
    if kind == "harness":
        return f"harness `{carrier['symbol']}`"
    if kind == "invariant":
        return f"invariant `{carrier['test']}`"
    if kind == "tool":
        return f"`tools/{carrier['script']}`"
    if kind == "artifact":
        return f"`validation/{carrier['file']}`"
    return str(carrier)


# ---------------------------------------------------------------------------
# Adjudication
# ---------------------------------------------------------------------------


def adjudicate(row: dict, eng: Engine, subj: Subject) -> dict:
    out = {
        "id": row["id"],
        "campaign": row.get("campaign", ""),
        "round": row.get("round"),
        "finding": row["finding"],
        "triage": row.get("triage", ""),
        "general_form": row.get("general_form") or "",
        "carrier": carrier_label(row.get("carrier")),
        "binding": None,
        "precondition": None,
        "verdict": "",
        "detail": "",
    }

    # A campaign with no DSL source cannot be measured, and an unmeasurable
    # build is never stageable. Reported per row so the artifact still shows
    # the full ledger the reviewer has to read.
    if not subj.has_source:
        out["verdict"] = "NO-SOURCE"
        out["detail"] = (
            f"campaign `{subj.name}` has no DSL stage files — nothing to bind against"
        )
        return out

    carrier = row.get("carrier")
    if carrier is None:
        disp = row.get("disposition")
        just = (row.get("justification") or "").strip()
        if disp in VALID_DISPOSITIONS and len(just) >= MIN_JUSTIFICATION:
            out["verdict"] = "DECLARED-UNCOVERABLE"
            out["detail"] = f"{disp}: {just}"
            return out
        out["verdict"] = "NO-GENERAL-FORM"
        if disp in VALID_DISPOSITIONS:
            out["detail"] = (
                f"disposition `{disp}` carries no substantive justification "
                f"(need ≥{MIN_JUSTIFICATION} chars); a bare label is not a reason"
            )
        else:
            out["detail"] = (
                "the instance was fixed; no general-form check was ever built, "
                "and no justified exemption is declared"
            )
        return out

    ok, why = carrier_exists(carrier, eng, subj)
    if not ok:
        out["verdict"] = "MISSING-CHECK"
        out["detail"] = why
        return out

    binding = row["binding"]
    count, detail = probe(binding, subj)
    out["detail"] = detail
    if count is None:
        # An artifact this build did not emit is "I could not look" — except
        # when the row also declares a precondition probe, which CAN look: a
        # zero precondition explains the absence (the compiler emits these
        # ledgers only over objects that exist), while a non-zero one is the
        # loud version of the same verdict — the campaign declares the class
        # and the build lost its ledger. Any other None stays MISSING-CHECK:
        # a present-but-unreadable artifact is format rot, not absence.
        aw = row.get("applies_when")
        if (
            binding.get("kind") == "artifact"
            and not subj.artifact_exists(binding["file"])
            and aw is not None
        ):
            pre, pre_detail = probe(aw, subj)
            if pre is None:
                out["verdict"] = "MISSING-CHECK"
                out["detail"] = f"`applies_when` probe could not run: {pre_detail}"
                return out
            out["precondition"] = pre
            if pre > 0:
                out["verdict"] = "MISSING-CHECK"
                out["detail"] = (
                    f"{detail}, yet {pre_detail} exist that the artifact should "
                    "cover — the campaign declares the class and the build "
                    "emitted no ledger for it"
                )
                return out
            out["binding"] = 0
            if not _absence_is_declared(binding, aw):
                out["precondition"] = None
                out["verdict"] = "UNBOUND"
                out["detail"] = (
                    f"{detail}, and {pre_detail} — but both zeros were counted "
                    "in the BUILD tree, which is a zero an emission defect can "
                    "manufacture; nothing here measured the campaign's own "
                    "declared design"
                )
                return out
            out["verdict"] = "INAPPLICABLE"
            out["detail"] = (
                f"{detail}; the defect class needs {pre_detail}, and this "
                "campaign declares none — nothing here can exercise the class"
            )
            return out
        out["verdict"] = "MISSING-CHECK"
        return out
    out["binding"] = count
    if count > 0:
        out["verdict"] = "BOUND"
        return out

    # A zero binding has two causes and they are NOT the same fact.
    #
    #   - The object class is simply absent from this campaign: a delve with no
    #     timed gate cannot have a timed-gate defect. INAPPLICABLE — counted,
    #     named to the owner, and NOT a refusal. The timed gate is an optional
    #     surface, and a campaign that declares none has made a design choice,
    #     not left a hole in the engine's coverage.
    #   - Objects that COULD carry the defect exist, but the declaration the
    #     check keys off is missing from them. UNBOUND, and a refusal — this is
    #     the exact shape of the island's nineteen-round vacuous green: hostile
    #     actors existed the whole time, `tier` did not, so the floor gate
    #     examined zero enemies and reported nothing. The class is PRESENT and
    #     no check binds to it, which is where the refusal belongs.
    #
    # `applies_when` names WHICH zero this is, and it is a measurement, never a
    # licence: an exemption a row can grant itself by declaring its own binding
    # class as its own precondition is not a gate, and `_absence_is_declared`
    # additionally demands that at least one of the two counts was taken over
    # the campaign SOURCE, which no defect can rewrite.
    aw = row.get("applies_when")
    if aw is None:
        # No DECLARED precondition probe — which is not the same as no
        # precondition MEASUREMENT. Where the probe COUNTS THE OBJECT CLASS
        # ITSELF — an identity-shaped predicate over the declared design, or a
        # campaign-source file class where the file is the object — the row's
        # own binding is its precondition, measured on this campaign, and
        # `load_ledger` refuses an `applies_when` that would restate it. Such a
        # zero is INAPPLICABLE (counted, the class is not here) and not UNBOUND
        # (a refusal, the class is here and the check is inert): saying "which
        # kind of zero this is was never measured" over a probe that measured
        # it is the gate reporting its own ignorance where it has a number.
        # For every declaration- or derivation-shaped probe the gate keeps
        # refusing to guess. `probe_is_self_measuring` admits only `dsl` and
        # `campaign` probes, so this branch is source-measured by construction.
        if probe_is_self_measuring(row["binding"], subj):
            why = (
                "the probe counts a campaign-source file class, where the file "
                "IS the object and no declaration stands behind it"
                if row["binding"].get("kind") == "campaign"
                else "the probe selects the object class by identity"
            )
            out["precondition"] = 0
            out["verdict"] = "INAPPLICABLE"
            out["detail"] = (
                f"{detail}; {why}, so its zero is the class measuring zero "
                "across the declared design — nothing this campaign declares "
                "can exercise the class"
            )
            return out
        out["verdict"] = "UNBOUND"
        out["detail"] = (
            f"{detail} — and the row declares no `applies_when` probe, so which "
            "kind of zero this is was never measured"
        )
        return out
    pre, pre_detail = probe(aw, subj)
    if pre is None:
        out["verdict"] = "MISSING-CHECK"
        out["detail"] = f"`applies_when` probe could not run: {pre_detail}"
        return out
    out["precondition"] = pre
    if pre == 0:
        if not _absence_is_declared(binding, aw):
            out["verdict"] = "UNBOUND"
            out["detail"] = (
                f"{detail}, and {pre_detail} — but both zeros were counted in "
                "the BUILD tree, which is a zero an emission defect can "
                "manufacture; nothing here measured the campaign's own "
                "declared design"
            )
            return out
        out["verdict"] = "INAPPLICABLE"
        out["detail"] = (
            f"{detail}; the defect class needs {pre_detail}, and this campaign "
            "declares none — nothing here can exercise the class"
        )
        return out
    out["verdict"] = "UNBOUND"
    out["detail"] = (
        f"{detail}, but {pre_detail} exist that could carry this defect — "
        "the check is inert over objects it should have something to say about"
    )
    return out


# ---------------------------------------------------------------------------
# Ledger loading + self-validation
# ---------------------------------------------------------------------------


def _unknown_clauses(pred: dict):
    """Every predicate clause in `pred` (arms included) this matcher ignores."""
    if not isinstance(pred, dict):
        return
    for k in pred:
        if k not in PREDICATE_CLAUSES:
            yield k
    for alt in pred.get("any_of") or []:
        yield from _unknown_clauses(alt)


def _only_excludes(pred: dict) -> bool:
    """Is this predicate, or any `any_of` arm of it, made of excluding clauses
    alone? Such a predicate selects every node but the ones it names."""
    if not isinstance(pred, dict):
        return False
    keys = [k for k in pred if k != "any_of"]
    if keys and all(k in EXCLUDING_CLAUSES for k in keys) and "any_of" not in pred:
        return True
    return any(_only_excludes(a) for a in pred.get("any_of") or [])


def load_ledger(path: pathlib.Path) -> dict:
    doc = json.loads(path.read_text(encoding="utf-8"))
    rows = doc.get("findings")
    if not isinstance(rows, list) or not rows:
        raise ValueError(f"{path}: `findings` must be a non-empty list")
    seen = set()
    for r in rows:
        for k in ("id", "finding"):
            if not r.get(k):
                raise ValueError(f"{path}: a row is missing `{k}`: {r!r}")
        if r["id"] in seen:
            raise ValueError(f"{path}: duplicate finding id `{r['id']}`")
        seen.add(r["id"])
        if r.get("carrier") is not None and not r.get("binding"):
            raise ValueError(
                f"{path}: row `{r['id']}` names a carrier but no binding probe — "
                "a carrier with no binding count is the vacuity this gate exists "
                "to expose, so it may not be declared"
            )
        # A `dsl` probe may only name a document this gate knows how to read.
        # Without this, the measured-zero branch in `_absent_stage_docs` turns a
        # MISTYPED filename into a silent zero: no build's manifest lists
        # `worldedits.json`, so the row would measure zero everywhere and go
        # quiet on every campaign forever. The widening and this guard are one
        # act — a name outside the vocabulary is a ledger defect, and it fails
        # loudly at load, for every campaign, before any verdict is reached.
        for key in ("binding", "applies_when"):
            b = r.get(key)
            if not isinstance(b, dict) or b.get("kind") != "dsl":
                continue
            # Every clause of the predicate is one this matcher implements.
            # `_matches` ignores a key it does not know, so a misspelled clause
            # imposes no restriction at all and the probe silently counts every
            # node in the document — the widest population, reported under the
            # narrowest description. Refused at load, for every campaign,
            # before any verdict is reached.
            for bad in _unknown_clauses(b.get("match") or {}):
                raise ValueError(
                    f"{path}: row `{r['id']}` `{key}` uses predicate clause "
                    f"`{bad}`, which this matcher does not implement — an "
                    "unrecognised clause restricts nothing, so the probe would "
                    "count every node in the document while describing itself "
                    f"as something narrower (known clauses: {', '.join(PREDICATE_CLAUSES)})"
                )
            if _only_excludes(b.get("match") or {}):
                raise ValueError(
                    f"{path}: row `{r['id']}` `{key}` has a predicate made only "
                    f"of excluding clauses ({', '.join(EXCLUDING_CLAUSES)}) — it "
                    "selects every node in the document but the ones it names, "
                    "so pair the exclusion with a clause that says what the "
                    "class IS"
                )
            for f in b.get("files") or []:
                if f not in Subject.STAGE_FILES:
                    raise ValueError(
                        f"{path}: row `{r['id']}` `{key}` names `{f}`, which is "
                        "not a stage document this gate reads — a document no "
                        "campaign can declare measures zero on every campaign, "
                        "which is a check that has gone quiet, not a check"
                    )
        if r.get("applies_when") is not None and r.get("applies_when") == r.get("binding"):
            raise ValueError(
                f"{path}: row `{r['id']}` declares its own binding probe as its "
                "own precondition — an exemption a row can grant itself is not "
                "a gate, so it may not be declared"
            )
    return doc


# ---------------------------------------------------------------------------
# Reporting
# ---------------------------------------------------------------------------


def render_report(doc: dict, subj: Subject, results: list[dict], strict: bool) -> str:
    by = {v: [r for r in results if r["verdict"] == v] for v in
          RED_VERDICTS + NOT_A_GAP_VERDICTS + EXEMPT_VERDICTS + PASS_VERDICTS}
    reds = [r for r in results if r["verdict"] in RED_VERDICTS]
    exempt = [r for r in results if r["verdict"] in EXEMPT_VERDICTS]
    if strict:
        reds = reds + exempt

    L = []
    # First line, so `is_gate_artifact` finds it in one header read. A file
    # carrying this is this gate's own output and is never evidence about a
    # build — see *An instrument does not write into what it measures*.
    L.append(f"<!-- {GATE_ARTIFACT_MARKER} -->")
    L.append(f"# Staging gate — `{subj.name}`")
    L.append("")
    L.append(f"- Campaign source: `{subj.campaign}`")
    L.append(f"- Build tree: `{subj.build}`")
    L.append(f"- Ledger: {len(results)} finding(s), {doc.get('ledger_version', '?')}")
    versions = ", ".join(f"{k} {v}" for k, v in sorted(subj.stage_versions.items()))
    L.append(f"- Declared dsl_version: {versions or '(none — no source)'}")
    L.append("- Subject stage: assembled (this build claims its content is complete)")
    n_excl = sum(
        1 for p in sorted(subj.build.rglob("*")) if p.is_file() and is_gate_artifact(p)
    )
    L.append(
        f"- Build-tree probes: {n_excl} gate artifact(s) excluded (recognised by "
        "the marker every one of them carries, never by name; a report is "
        "refused inside the tree it measures)"
    )
    L.append("")
    L.append("## Verdict")
    L.append("")
    verdict = "REFUSED — do not stage" if reds else "STAGEABLE"
    L.append(f"**{verdict}**")
    L.append("")
    for v in RED_VERDICTS:
        L.append(f"- `{v}`: {len(by[v])}")
    n_inap = len(by["INAPPLICABLE"])
    L.append(
        f"- `INAPPLICABLE`: {n_inap} "
        "(the class measured zero across the declared design — an optional "
        "surface this campaign does not use; counted, not refused, and this "
        "session cannot meet any of them)"
    )
    n_unc = len(by["DECLARED-UNCOVERABLE"])
    L.append(
        f"- `DECLARED-UNCOVERABLE`: {n_unc} "
        "(justified; each is a standing risk item at this staging review)"
    )
    L.append(f"- `BOUND`: {len(by['BOUND'])}")
    L.append("")

    L.append("## Per-finding coverage")
    L.append("")
    L.append(
        "| # | Rd | Finding | General form | Check | Binds | Verdict |"
    )
    L.append("|---|----|---------|--------------|-------|-------|---------|")
    for r in results:
        binds = "—" if r["binding"] is None else str(r["binding"])
        if r["verdict"] == "INAPPLICABLE":
            binds = f"0 / pre {r['precondition']}"
        rnd = "" if r["round"] is None else f"r{r['round']}"
        L.append(
            f"| {r['id']} | {rnd} | {esc(r['finding'])} | {esc(r['general_form']) or '—'} "
            f"| {esc(r['carrier'])} | {binds} | **{r['verdict']}** |"
        )
    L.append("")

    if reds:
        L.append("## Red list — every row that blocks staging")
        L.append("")
        for r in reds:
            L.append(f"### {r['id']} — `{r['verdict']}`")
            L.append("")
            L.append(f"- Finding: {r['finding']}")
            if r["general_form"]:
                L.append(f"- General form: {r['general_form']}")
            L.append(f"- Check: {r['carrier']}")
            L.append(f"- Why: {r['detail']}")
            L.append("")

    inap = by["INAPPLICABLE"]
    if inap:
        L.append("## Inapplicable — classes this campaign contains no object of")
        L.append("")
        L.append(
            "These do NOT refuse the build. The class measured zero across the "
            "declared design, so the surface is an optional one this campaign "
            "did not use — a design choice, not a hole in the engine's "
            "coverage; a surface the DSL requires cannot be absent from a build "
            "that compiled at all. A check binds where the object is, and the "
            "refusal belongs on the other side: the class is present and "
            "nothing binds to it (`UNBOUND`)."
        )
        L.append("")
        L.append(
            "They are counted here because a pass must never read as coverage. "
            "This is the list of past defect classes the owner's session on "
            "this campaign cannot meet — carry it into the round summary, class "
            "by class, exactly as rule 4 requires."
        )
        L.append("")
        for r in inap:
            L.append(f"- **{r['id']}** — {r['finding']} — _{r['detail']}_")
        L.append("")

    unc = by["DECLARED-UNCOVERABLE"]
    if unc:
        L.append("## Declared uncoverable — no machine form is possible")
        L.append("")
        L.append(
            "These do not fail the gate (playtest-methodology.md rule 2 permits "
            "*a declared, justified reason none is possible*). Rule 4 makes each "
            "one a risk item to read aloud at this staging review."
        )
        L.append("")
        for r in unc:
            L.append(f"- **{r['id']}** — {r['finding']} — _{r['detail']}_")
        L.append("")

    return "\n".join(L) + "\n"


def esc(s: str) -> str:
    return str(s).replace("|", "\\|").replace("\n", " ")


def _inside(path: pathlib.Path, root: pathlib.Path) -> bool:
    """Does `path` resolve to somewhere under `root`?

    Resolved on both sides, so a symlink, a `..` or a relative spelling cannot
    smuggle a gate artifact into the measured tree under a name that does not
    look like one. `Path.resolve()` does not require the file to exist, which
    matters: nothing has been written yet when this is asked.
    """
    try:
        path.resolve().relative_to(root.resolve())
    except ValueError:
        return False
    return True


def build_fingerprint(build: pathlib.Path) -> str | None:
    """This build tree's identity, for an admission token to bind to.

    `manifest.json` is the compiler's reproducibility index over the WHOLE
    output tree, so hashing it identifies the build without walking it — and a
    rebuilt or edited tree cannot reuse an older token. A tree with no manifest
    has no identity and therefore cannot be admitted at all.
    """
    m = build / "manifest.json"
    if not m.is_file():
        return None
    return hashlib.sha256(m.read_bytes()).hexdigest()


# ---------------------------------------------------------------------------
# The machine proofs: the build is completable, and its world is its model
# ---------------------------------------------------------------------------
#
# The ledger question above is COVERAGE. A build can carry a live check for
# every class and still not be completable, or still place a world the proofs
# never saw: the Treehouse Camp was admitted with its bot critical path red and
# 6,607 `structure_void` blocks in its server save that the engine's model did
# not hold. So no token is minted without two records of THIS build, each named
# by the sha256 of its `manifest.json` (the fingerprint the token binds):
#
# - `--run-report`: the bot ladder's `run-report.json` (`validation/bot-run.sh`),
#   whose `build.manifest_sha256` the harness stamps. Refused when absent, for
#   another build, a harness crash, without a `critical-path` stage that ran and
#   passed, or with any stage that ran red.
# - `--written-world`: `tools/ci/check-written-world.py --record` (`DW0955`,
#   `DW1040`), the world the pinned server built compared cell by cell and
#   object by object with the world the engine writes. Refused when absent, for
#   another build, without the object comparison, or not a pass on both.
# - `--branch-runs`: `validation/branch-runs.sh`'s merged `branch-runs.json`,
#   owed exactly when the build plans story worlds (its
#   `validation/branch-plan.json` names a branch). Every branch that plan names
#   must have been walked to a pass on THIS build (each driven row carries the
#   `manifest_sha256` its run stamped); a branch the plan declares and no world
#   realizes is refused. The critical path alone is one world of several.
#
# `--stage-anyway "<reason>"` overrides both like every other refusal, and the
# refusals it overrode are printed one per line and recorded in the token.
# `--coverage-only` asks the ledger question alone and writes no token at all,
# so it cannot stage anything.


def _read_record(path: pathlib.Path | None, flag: str, what: str) -> tuple[dict | None, str | None]:
    if path is None:
        return None, f"no {what} was presented ({flag} <path>)"
    if not path.is_file():
        return None, f"{flag} {path} does not exist"
    try:
        doc = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError) as e:
        return None, f"{flag} {path} is not readable JSON ({e})"
    if not isinstance(doc, dict):
        return None, f"{flag} {path} is not a JSON object"
    return doc, None


def branch_run_refusals(
    fingerprint: str | None,
    build: pathlib.Path,
    branch_runs: pathlib.Path | None,
) -> tuple[list[str], dict | None]:
    """Every reason the branch runs do not admit this build, and what they
    established. The build's own `validation/branch-plan.json` decides whether
    any are owed: no plan, or a plan naming no branch, owes none (`None`)."""
    plan_path = build / "validation" / "branch-plan.json"
    if not plan_path.is_file():
        return [], None
    try:
        plan = json.loads(plan_path.read_text(encoding="utf-8"))
    except (OSError, ValueError) as e:
        return [f"branch runs: {plan_path} is not readable JSON ({e})"], None
    planned = [b.get("id") for b in plan.get("branches") or [] if isinstance(b, dict)]
    unrealized = list(plan.get("branches_unrealized") or [])
    if not planned and not unrealized:
        return [], None
    reasons: list[str] = [
        f"branch runs: `{b}` is declared and no story world realizes it (DW0482)" for b in unrealized
    ]
    doc, err = _read_record(branch_runs, "--branch-runs", "branch-runs record")
    if err:
        reasons.append(
            f"branch runs: {err} — this build plans {len(planned)} story world(s) "
            f"({', '.join(planned)}), and the critical path walks one"
        )
        return reasons, None
    if doc.get("campaign_id") != plan.get("campaign_id"):
        reasons.append(
            f"branch runs: {branch_runs} is a run of `{doc.get('campaign_id')}`, this build is "
            f"`{plan.get('campaign_id')}`"
        )
    rows = {r.get("branch"): r for r in doc.get("branches") or [] if isinstance(r, dict)}
    passed = 0
    for bid in planned:
        row = rows.get(bid)
        if row is None:
            reasons.append(f"branch runs: `{bid}` has no row in {branch_runs}")
        elif not row.get("ran"):
            reasons.append(f"branch runs: `{bid}` did not run ({row.get('reason') or 'no reason given'})")
        elif row.get("manifest_sha256") != fingerprint:
            reasons.append(
                f"branch runs: `{bid}` ran on another build (manifest "
                f"{(row.get('manifest_sha256') or 'none')[:12]}…, this tree {(fingerprint or 'none')[:12]}…)"
            )
        elif not row.get("passed"):
            reasons.append(f"branch runs: `{bid}` is RED")
        else:
            passed += 1
    proven = {
        "record_sha256": hashlib.sha256(branch_runs.read_bytes()).hexdigest(),
        "passed": passed,
        "planned": len(planned),
    }
    return reasons, proven


# spec-0147 §6, §8: the build's record of the premises its plays state.
PLAYS_RECORD = "validation/plays.json"
# The code set of the spec: a manifest that lists all five was built by an engine
# that writes the record, so a build of it without one is unreadable, not empty.
PLAYS_CODES = frozenset({"DW1159", "DW1160", "DW1161", "DW1162", "DW1163"})
_HEX64 = re.compile(r"^[0-9a-f]{64}$")


# spec-0149 §8: the build's trial plan and the campaign's ledger of verdicts.
TRIAL_PLAN = "validation/trial-plan.json"
TRIAL_LEDGER = ".out/trial-ledger.json"


def _canonical_sha(value) -> str:
    """The SHA-256 of `value`'s canonical form: `delvec fmt`'s (keys sorted,
    two-space indent, non-ASCII raw, one trailing newline), the form
    `dsl::canonical` writes."""
    text = json.dumps(value, sort_keys=True, indent=2, ensure_ascii=False) + "\n"
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


def _self_hash_holds(row) -> bool:
    """Whether a record's `sha256` is the SHA-256 of its canonical form
    without that member."""
    if not isinstance(row, dict) or not isinstance(row.get("sha256"), str):
        return False
    rest = {k: v for k, v in row.items() if k != "sha256"}
    return _canonical_sha(rest) == row["sha256"]


def read_trial_ledger(campaign: pathlib.Path | None) -> tuple[dict[str, dict], str | None, str | None]:
    """The campaign's trial ledger: every row whose own hash holds, by play
    (the first of a play's rows), the SHA-256 of the file (`None` when there
    is none), and why it could not be read (`None` when it could). An
    unreadable ledger is read as empty."""
    if campaign is None:
        return {}, None, None
    path = campaign / TRIAL_LEDGER
    try:
        raw = path.read_bytes()
    except FileNotFoundError:
        return {}, None, None
    except OSError as e:
        return {}, None, f"{path}: {e}"
    sha = hashlib.sha256(raw).hexdigest()
    try:
        doc = json.loads(raw.decode("utf-8"))
    except ValueError as e:
        return {}, sha, f"not JSON ({e})"
    rows = doc.get("rows") if isinstance(doc, dict) else None
    if not isinstance(rows, list):
        return {}, sha, "no `rows` list"
    kept: dict[str, dict] = {}
    for r in rows:
        play = r.get("play") if isinstance(r, dict) else None
        if isinstance(play, str) and _self_hash_holds(r) and play not in kept:
            kept[play] = r
    return kept, sha, None


def premise_state(plan_key: str | None, row: dict | None) -> str:
    """**The one answer to "what is the state of this premise"** (spec-0149
    §8): the plan's key for the play against the ledger's row for it — the
    comparison `delvec::trial::state_of` makes, held to it by an agreement
    test. `row` is a row whose own hash holds."""
    if plan_key is None or row is None or row.get("key") != plan_key:
        return "untried"
    return {"green": "tried", "red": "red"}.get(row.get("verdict"), "untried")


def premise_states(build: pathlib.Path, campaign: pathlib.Path | None, plays: list[dict]) -> tuple[dict, dict]:
    """The state of each play of `plays` (rows of `validation/plays.json`),
    by id, with its plan row and its ledger row; and what was read (the
    digests of the plan and the ledger, and why the ledger is unreadable)."""
    plan_path = build / TRIAL_PLAN
    plan_rows: dict[str, dict] = {}
    plan_sha = None
    try:
        raw = plan_path.read_bytes()
        plan_sha = hashlib.sha256(raw).hexdigest()
        plan = json.loads(raw.decode("utf-8"))
        for r in plan.get("trials") or []:
            if isinstance(r, dict) and isinstance(r.get("play"), str):
                plan_rows.setdefault(r["play"], r)
    except (OSError, ValueError, AttributeError):
        pass
    ledger, ledger_sha, unreadable = read_trial_ledger(campaign)
    states = {}
    for row in plays:
        pid, premise = row.get("id"), row.get("premise")
        trial = plan_rows.get(pid)
        key = trial.get("key") if trial and trial.get("premise") == premise else None
        states[pid] = (premise_state(key, ledger.get(pid)), trial, ledger.get(pid))
    return states, {"plan_sha256": plan_sha, "ledger_sha256": ledger_sha, "ledger_unreadable": unreadable}


def _step_says(trial: dict | None, step) -> str:
    """A step as the document writes it, from the plan (`steps/<j>: <says>`)."""
    if not isinstance(step, int):
        return "no step"
    steps = (trial or {}).get("steps") or []
    says = steps[step].get("says") if 0 <= step < len(steps) and isinstance(steps[step], dict) else None
    return f"steps/{step}: {says or '?'}"


def _rests_on(row: dict) -> str:
    """What rests on a play's premise, as the row lists it (pointers to the
    objectives, triggers and steps that read the condition it leaves true)."""
    rests = row.get("rests_on")
    if not isinstance(rests, list) or not rests:
        return "nothing the row lists"
    return ", ".join(r if isinstance(r, str) else json.dumps(r, sort_keys=True) for r in rests)


def read_plays_record(build: pathlib.Path) -> tuple[list[dict] | None, bytes | None, str | None]:
    """**The one reader of the build's `validation/plays.json`** (spec-0147
    §6): its rows, its bytes, and why it could not be read (`None` when it
    could). A record whose `stated` disagrees with its rows is unreadable."""
    path = build / PLAYS_RECORD
    try:
        raw = path.read_bytes()
        doc = json.loads(raw.decode("utf-8"))
    except (OSError, ValueError) as e:
        return None, None, f"premises: {PLAYS_RECORD} is not readable JSON ({e})"
    rows = doc.get("plays") if isinstance(doc, dict) else None
    if not isinstance(rows, list) or not all(isinstance(r, dict) for r in rows):
        return None, None, f"premises: {PLAYS_RECORD} has no `plays` list of rows — its count of premises is unreadable"
    stated = doc.get("stated")
    if stated != len(rows):
        return None, None, (
            f"premises: {PLAYS_RECORD} states {stated!r} play(s) and lists {len(rows)} row(s) — "
            "a count that disagrees with its rows is unreadable"
        )
    return rows, raw, None


def premise_refusals(build: pathlib.Path, campaign: pathlib.Path | None = None, bot: dict[str, str] | None = None) -> tuple[list[str], dict | None]:
    """Every reason the premises a build states do not admit it, and what the
    record established (carried into the token as `proven.premises`).

    `None` for the second member means no record was owed and none was read: the
    build's manifest does not list the code set of the spec (an engine that never
    wrote one) and `validation/plays.json` is absent. A record that is present is
    always read, whatever engine wrote it.

    `bot` is the bot's verdict by play (`bot_play_refusals`); a premise it
    performed that is red or untried says so, because a performance clears no
    red and tries no premise (spec-0150 §6.2).
    """
    path = build / PLAYS_RECORD
    engine = BuildingEngine(build)
    owed = engine.codes is not None and PLAYS_CODES <= engine.codes
    if not path.is_file():
        if not owed:
            return [], None
        return [
            f"premises: {PLAYS_RECORD} is absent from a build whose manifest lists the code "
            "set of spec-0147 — the build's count of premises is unreadable, and an "
            "unreadable count is never read as zero premises"
        ], None
    rows, raw, why = read_plays_record(build)
    if rows is None:
        return [why], None
    reasons: list[str] = []
    seen: set[str] = set()
    bot = bot or {}
    states, read = premise_states(build, campaign, [r for r in rows if isinstance(r.get("id"), str)])
    counts = {"tried": 0, "red": 0, "untried": 0}
    for i, row in enumerate(rows):
        pid, premise = row.get("id"), row.get("premise")
        if not isinstance(pid, str) or not isinstance(premise, str) or not _HEX64.match(premise):
            reasons.append(
                f"premises: row {i} of {PLAYS_RECORD} names no play id with a 64-digit premise hash — unreadable"
            )
            continue
        if pid in seen:
            reasons.append(f"premises: {PLAYS_RECORD} lists `{pid}` twice — unreadable")
            continue
        seen.add(pid)
        state, trial, verdict = states[pid]
        counts[state] += 1
        if state == "red":
            reasons.append(
                f"premise red: `{pid}` (premise {premise}) rests on {_rests_on(row)} — its trial "
                f"is {verdict.get('code', '?')} at {_step_says(trial, verdict.get('step'))}: "
                f"{verdict.get('arm', '?')} (the server said: {verdict.get('message', 'nothing')}); "
                "the play did not do on the pinned game what it states, and it is repaired in the "
                "campaign, never by running the trial again"
                + ("; the bot performed it, and a performance clears no red" if bot.get(pid) == "performed" else "")
            )
        elif state == "untried":
            reasons.append(
                f"premise untried: `{pid}` (premise {premise}) rests on {_rests_on(row)} — "
                "no trial has held it at this build; it is taken as true by the build and by "
                "nothing else"
                + ("; the bot performed it, and a performance tries no premise" if bot.get(pid) == "performed" else "")
            )
    if read["ledger_unreadable"]:
        reasons.append(
            f"premises: the trial ledger {TRIAL_LEDGER} is unreadable ({read['ledger_unreadable']}) "
            "and is read as empty"
        )
    proven = {
        "stated": len(rows),
        "tried": counts["tried"],
        "red": counts["red"],
        "untried": counts["untried"],
        "plays_sha256": hashlib.sha256(raw).hexdigest(),
        "plan_sha256": read["plan_sha256"],
        "ledger_sha256": read["ledger_sha256"],
    }
    return reasons, proven


# spec-0150 §6, §6.2: what the bot performed, joined to the premises' states.
# The run report's `plays` record, the keys read (and no other):
#   plays.on_path, plays.performed, plays.failed          (counts)
#   plays.rows[].play, .premise, .verdict                 ("performed" | "failed")
#   plays.rows[].finding.class, .step, .says              (a failed row's finding)
# The critical path's record is `plays` of the run report; a world's is `plays`
# of its row in `branch-runs.json`. `on_path` is checked against the path the
# record names: the `perform` steps `of` a play that the exported file holds.
BOT_COMPILER_CLASSES = frozenset({"given", "leg", "target", "pick", "input"})
BOT_CONTENT_CLASSES = frozenset({"yield", "outcome"})


def _perform_count(path: pathlib.Path) -> tuple[int | None, str | None]:
    """The `perform` steps `of` a play that an exported path holds, and why
    the path could not be read."""
    try:
        doc = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError) as e:
        return None, f"{path.name} is not readable JSON ({e})"
    steps = doc.get("steps") if isinstance(doc, dict) else None
    if not isinstance(steps, list):
        return None, f"{path.name} has no `steps` list"
    n = sum(
        1
        for s in steps
        if isinstance(s, dict) and s.get("action") == "perform" and isinstance(s.get("of"), dict) and "play" in s["of"]
    )
    return n, None


def _read_plays_section(
    label: str, record, premises: dict[str, str], on_path: int | None, why: str | None
) -> tuple[list[dict] | None, str | None]:
    """A run's `plays` record as rows, or why it is unreadable. `on_path` is
    what the path the run names holds, counted from the path itself."""
    if why is not None:
        return None, f"bot plays: {label}: {why}"
    if not isinstance(record, dict):
        return None, f"bot plays: {label}: the `plays` record is not an object — unreadable"
    counts = {k: record.get(k) for k in ("on_path", "performed", "failed")}
    if not all(isinstance(v, int) and not isinstance(v, bool) and v >= 0 for v in counts.values()):
        return None, (
            f"bot plays: {label}: `plays` states {counts} — each of on_path, performed and failed is a "
            "count, and a missing one is unreadable, never zero"
        )
    rows = record.get("rows")
    if not isinstance(rows, list) or not all(isinstance(r, dict) for r in rows):
        return None, f"bot plays: {label}: `plays` has no `rows` list — unreadable"
    if counts["performed"] + counts["failed"] != counts["on_path"]:
        return None, (
            f"bot plays: {label}: {counts['performed']} performed and {counts['failed']} failed "
            f"of {counts['on_path']} on the path — a run that did not reach every play is untraversed"
        )
    if counts["on_path"] != on_path:
        return None, (
            f"bot plays: {label}: the run states {counts['on_path']} play(s) on its path and the "
            f"path holds {on_path} `perform` step(s) of a play — unreadable"
        )
    tally = {"performed": 0, "failed": 0}
    for r in rows:
        play, v = r.get("play"), r.get("verdict")
        if v not in tally or not isinstance(play, str):
            return None, f"bot plays: {label}: a row names play {play!r} with verdict {v!r} — unreadable"
        if play not in premises:
            return None, f"bot plays: {label}: row `{play}` is a play this build does not state — unreadable"
        if r.get("premise") != premises[play]:
            return None, (
                f"bot plays: {label}: row `{play}` carries premise {str(r.get('premise'))[:12]}…, "
                f"this build's is {premises[play][:12]}… — the run is of another build's play, unreadable"
            )
        if v == "failed" and not (isinstance(r.get("finding"), dict) and isinstance(r["finding"].get("class"), str)):
            return None, f"bot plays: {label}: failed row `{play}` carries no finding with a class — unreadable"
        tally[v] += 1
    if tally != {"performed": counts["performed"], "failed": counts["failed"]} or len(rows) != counts["on_path"]:
        return None, (
            f"bot plays: {label}: its {len(rows)} row(s) say {tally['performed']} performed and "
            f"{tally['failed']} failed, its counts {counts['performed']} and {counts['failed']} — unreadable"
        )
    return rows, None


def _finding_says(finding: dict) -> str:
    cls = finding.get("class")
    step = finding.get("step")
    where = f"at step {step}" if isinstance(step, int) else "at no step"
    if cls in BOT_COMPILER_CLASSES:
        owner = "a class of the compiler's output: the engine's defect"
    elif cls in BOT_CONTENT_CLASSES:
        owner = (
            "a class of the campaign's content: it differs in the state the walk leaves, "
            "the input a client makes, or the server that ships"
        )
    elif cls == "refused":
        owner = "a class of the toolchain"
    else:
        owner = "a class the gate does not know"
    return f"{cls} {where} ({owner}): {finding.get('says') or 'no sentence given'}"


def bot_play_refusals(
    fingerprint: str | None,
    build: pathlib.Path,
    run_report: pathlib.Path | None,
    branch_runs: pathlib.Path | None,
) -> tuple[list[str], dict | None, dict[str, str]]:
    """What the bot performed of the plays the build states, joined to the
    premises (spec-0150 §6.2): the refusals, what was counted (carried into
    the token as `proven.bot_plays`; `None` when the build holds no readable
    record of plays), and the bot's verdict by play id (`failed` when any
    report that reached it failed it, else `performed`). A report of another
    build is refused where `proof_refusals` refuses it and is not joined."""
    premise_rows, _, _ = read_plays_record(build)
    if premise_rows is None:
        return [], None, {}
    premises = {
        r["id"]: r["premise"]
        for r in premise_rows
        if isinstance(r.get("id"), str) and isinstance(r.get("premise"), str)
    }
    reasons: list[str] = []
    reports: list[tuple[str, list[dict]]] = []

    def take(label: str, path: pathlib.Path | None, record, present: bool) -> None:
        on_path, why = (None, "its path is not named") if path is None else _perform_count(path)
        if not present:
            # No record at all: nothing is owed only when the path holds no play.
            if on_path:
                reasons.append(
                    f"bot plays: {label}: the run carries no `plays` record and its path holds "
                    f"{on_path} `perform` step(s) of a play — the report is unreadable, never read as zero plays"
                )
            return
        rows, bad = _read_plays_section(label, record, premises, on_path, why)
        if bad:
            reasons.append(bad)
            return
        reports.append((label, rows))

    if run_report is not None and run_report.is_file():
        try:
            doc = json.loads(run_report.read_text(encoding="utf-8"))
        except (OSError, ValueError):
            doc = None
        if isinstance(doc, dict) and (doc.get("build") or {}).get("manifest_sha256") == fingerprint:
            take("critical path", build / "critical-path.json", doc.get("plays"), "plays" in doc)
    plan_rows: dict[str, dict] = {}
    planned: list[str] = []
    try:
        plan = json.loads((build / "validation" / "branch-plan.json").read_text(encoding="utf-8"))
        for b in plan.get("branches") or []:
            if isinstance(b, dict) and isinstance(b.get("id"), str):
                plan_rows[b["id"]] = b
                planned.append(b["id"])
    except (OSError, ValueError, AttributeError):
        pass
    if branch_runs is not None and branch_runs.is_file():
        try:
            bdoc = json.loads(branch_runs.read_text(encoding="utf-8"))
        except (OSError, ValueError):
            bdoc = None
        for row in (bdoc.get("branches") if isinstance(bdoc, dict) else None) or []:
            if not isinstance(row, dict) or not row.get("ran") or row.get("manifest_sha256") != fingerprint:
                continue
            bid = row.get("branch")
            if bid not in plan_rows:
                continue
            rel = plan_rows[bid].get("path")
            path = build / "validation" / rel if isinstance(rel, str) else None
            take(f"world run `{bid}`", path, row.get("plays"), "plays" in row)

    covered = {label for label, _ in reports}
    verdicts: dict[str, str] = {}
    failures: list[tuple[str, dict, str]] = []
    for label, rows in reports:
        for r in rows:
            if r["verdict"] == "failed":
                verdicts[r["play"]] = "failed"
                failures.append((r["play"], r["finding"], label))
            else:
                verdicts.setdefault(r["play"], "performed")
    for play, finding, label in failures:
        reasons.append(
            f"bot failed: `{play}` in the {label} — {_finding_says(finding)}; the play held when a test "
            "body made its steps by the server's own functions from the state the build established, "
            "and did not when a client made them after walking there"
        )
    k = sum(1 for v in verdicts.values() if v == "performed")
    f = sum(1 for v in verdicts.values() if v == "failed")
    unreached = sorted(p for p in premises if p not in verdicts)
    every_path = {"critical path"} | {f"world run `{b}`" for b in planned}
    covers = every_path <= covered
    print(f"plays: {k} performed, {f} failed of {len(premises)} stated, over {len(reports)} report(s)", file=sys.stderr)
    print(
        f"plays: {len(unreached)} of {len(premises)} stated reached by no report; the reports "
        f"{'cover' if covers else 'do not cover'} every exported path "
        f"({len(every_path & covered)} of {len(every_path)})",
        file=sys.stderr,
    )
    if covers and unreached:
        reasons.append(
            f"bot plays: {len(unreached)} play(s) stated by the build and reached by no report though "
            f"the reports cover every exported path ({', '.join('`' + p + '`' for p in unreached)}) — "
            "no path performs them"
        )
    proven = {
        "stated": len(premises),
        "performed": k,
        "failed": f,
        "unreached": len(unreached),
        "reports": len(reports),
        "covers_every_path": covers,
    }
    return reasons, proven, verdicts


def proof_refusals(
    fingerprint: str | None,
    run_report: pathlib.Path | None,
    written_world: pathlib.Path | None,
    build_tree: pathlib.Path | None = None,
    branch_runs: pathlib.Path | None = None,
    campaign: pathlib.Path | None = None,
) -> tuple[list[str], dict]:
    """Every reason the machine proofs do not admit this build, and what they
    established (carried into the token). Empty list = all proven. The branch
    runs are judged when `build_tree` is given (the tree whose plan says whether any
    are owed)."""
    reasons: list[str] = []
    proven: dict = {}
    short = (fingerprint or "none")[:12]

    doc, err = _read_record(run_report, "--run-report", "bot ladder run report")
    if err:
        reasons.append(f"critical path: {err}")
    else:
        build = doc.get("build") if isinstance(doc.get("build"), dict) else {}
        sha = build.get("manifest_sha256")
        stages = {s.get("stage"): s for s in doc.get("stages") or [] if isinstance(s, dict)}
        cp = stages.get("critical-path")
        red = [
            name for name, s in stages.items()
            if s.get("ran") and (not s.get("passed") or s.get("failures"))
        ]
        if not sha:
            reasons.append(
                f"critical path: {run_report} names no build (`build.manifest_sha256` is "
                "absent) — a run of no identifiable tree proves nothing about this one"
            )
        elif sha != fingerprint:
            reasons.append(
                f"critical path: {run_report} is a run of another build (manifest "
                f"{sha[:12]}…, this tree {short}…) — run the ladder on this build"
            )
        if doc.get("harness_crash"):
            reasons.append(
                f"critical path: the harness crashed ({doc['harness_crash']}) — the run "
                "reached no verdict"
            )
        if cp is None or not cp.get("ran"):
            reasons.append(f"critical path: {run_report} records no critical-path stage that ran")
        for name in red:
            fails = stages[name].get("failures") or []
            reasons.append(
                f"critical path: stage `{name}` is RED ({len(fails)} failure(s))"
                + (f": {fails[0]}" if fails else "")
            )
        proven["run_report_sha256"] = hashlib.sha256(run_report.read_bytes()).hexdigest()
        proven["stages"] = {n: bool(s.get("ran") and s.get("passed") and not s.get("failures")) for n, s in sorted(stages.items()) if s.get("ran")}

    doc, err = _read_record(written_world, "--written-world", "written-world record")
    if err:
        reasons.append(f"written world (DW0955): {err}")
    else:
        sha = doc.get("manifest_sha256")
        classes = doc.get("classes") if isinstance(doc.get("classes"), dict) else {}
        if doc.get("check") != "written-world":
            reasons.append(f"written world (DW0955): {written_world} is not a written-world record")
        elif sha != fingerprint:
            reasons.append(
                f"written world (DW0955): {written_world} compares another build (manifest "
                f"{(sha or 'none')[:12]}…, this tree {short}…)"
            )
        objs = doc.get("objects") if isinstance(doc.get("objects"), dict) else None
        if objs is None:
            reasons.append(
                f"written world (DW1040): {written_world} carries no placed-object comparison — "
                "a record of the cells alone is half the comparison; record it again with this "
                "tree's tools/ci/check-written-world.py"
            )
        elif objs.get("verdict") != "pass":
            first = (objs.get("sample") or ["?"])[0]
            reasons.append(
                f"written world (DW1040): {objs.get('differing', '?')} placed object(s) differ in "
                f"no class; first: {first}"
            )
        cells_red = doc.get("cells_verdict", doc.get("verdict")) != "pass"
        items_red = (doc.get("item_entities") or {}).get("entities", 0) > (
            doc.get("item_entities") or {}
        ).get("declared", 0)
        if doc.get("verdict") != "pass" and (cells_red or items_red):
            sample = doc.get("model_sample") or []
            first = (
                f"; first {sample[0].get('cell')}: written {sample[0].get('written')} / server "
                f"{sample[0].get('server')}"
                if sample
                else ""
            )
            items = doc.get("item_entities") or {}
            loose = ""
            if items.get("entities", 0) > items.get("declared", 0):
                lying = items.get("sample") or []
                at = f", first {lying[0].get('item')} at {lying[0].get('pos')}" if lying else ""
                loose = (
                    f"; {items['entities']} item entit(y/ies) lie in the save against "
                    f"{items.get('declared', 0)} declared{at}"
                )
            reasons.append(
                f"written world (DW0955): the server's world is not the engine's model — "
                f"{classes.get('model', '?')} cell(s) of {doc.get('compared', '?')} compared "
                f"differ{first}{loose}"
            )
        proven["written_world"] = {
            "record_sha256": hashlib.sha256(written_world.read_bytes()).hexdigest(),
            "compared": doc.get("compared"),
            "model": classes.get("model"),
            "objects": (objs or {}).get("differing"),
        }
    if build_tree is not None:
        branch_reasons, branch_proven = branch_run_refusals(fingerprint, build_tree, branch_runs)
        reasons.extend(branch_reasons)
        if branch_proven is not None:
            proven["branch_runs"] = branch_proven
        bot_reasons, bot_proven, verdicts = bot_play_refusals(fingerprint, build_tree, run_report, branch_runs)
        premise_reasons, premise_proven = premise_refusals(build_tree, campaign, verdicts)
        reasons.extend(premise_reasons)
        if premise_proven is not None:
            proven["premises"] = premise_proven
        reasons.extend(bot_reasons)
        if bot_proven is not None:
            proven["bot_plays"] = bot_proven
    return reasons, proven


# spec-0151 §9, §10.9, §11: what a proven build leaves of its checks.
PROOF_LEDGER = ".out/proof-ledger.json"
CRAFT_REPORT = "validation/craft-report.json"


def read_proof_ledger(campaign: pathlib.Path, fingerprint: str | None) -> tuple[dict | None, str | None]:
    """The campaign's proof ledger (`delvec build` writes it beside the store),
    and why it is not evidence about THIS build (`None` when it is). A ledger
    is the build's own record of how many checks ran and how many were kept; one
    written for another manifest says nothing about this tree, so it is
    returned as absent, never read as a count."""
    path = campaign / PROOF_LEDGER
    try:
        doc = json.loads(path.read_text(encoding="utf-8"))
    except FileNotFoundError:
        return None, f"{PROOF_LEDGER} is absent"
    except (OSError, ValueError) as e:
        return None, f"{PROOF_LEDGER} is not readable JSON ({e})"
    counts = [doc.get(k) if isinstance(doc, dict) else None for k in ("checks", "ran", "kept")]
    if not all(isinstance(c, int) and not isinstance(c, bool) and c >= 0 for c in counts):
        return None, f"{PROOF_LEDGER} states no count of checks, ran and kept"
    if doc.get("manifest_sha256") != fingerprint:
        return None, f"{PROOF_LEDGER} is the ledger of another manifest, not this build's"
    return doc, None


def checks_record(campaign: pathlib.Path, fingerprint: str | None) -> dict:
    """The token's `proven.checks`: how many checks this build ran and how many
    it kept, from its proof ledger, with the ledger's digest. A figure the ledger
    does not give for this build is `None` and `why` says so."""
    doc, why = read_proof_ledger(campaign, fingerprint)
    if doc is None:
        return {"checks": None, "ran": None, "kept": None, "cold": None, "ledger_sha256": None, "why": why}
    return {
        "checks": doc["checks"],
        "ran": doc["ran"],
        "kept": doc["kept"],
        "cold": doc.get("cold"),
        "ledger_sha256": hashlib.sha256((campaign / PROOF_LEDGER).read_bytes()).hexdigest(),
        "why": None,
    }


def craft_record(build: pathlib.Path) -> dict:
    """The token's `proven.craft`: the count of the build's craft reports by
    intent, from `validation/craft-report.json`. Read and carried, and nothing
    is refused for a report: a report is a property no document declared. A
    build that wrote none (a look build) carries `None` and says why."""
    path = build / CRAFT_REPORT
    try:
        raw = path.read_bytes()
        doc = json.loads(raw.decode("utf-8"))
    except FileNotFoundError:
        return {"reports": None, "by_intent": None, "declared": None, "sha256": None, "why": f"{CRAFT_REPORT} is absent"}
    except (OSError, ValueError) as e:
        return {"reports": None, "by_intent": None, "declared": None, "sha256": None, "why": f"{CRAFT_REPORT} is not readable JSON ({e})"}
    rows = doc.get("reports") if isinstance(doc, dict) else None
    intents = doc.get("intents") if isinstance(doc, dict) else None
    if not isinstance(rows, list) or not isinstance(intents, list):
        return {"reports": None, "by_intent": None, "declared": None, "sha256": None, "why": f"{CRAFT_REPORT} has no `reports` and `intents` lists"}
    by_intent: dict[str, int] = {}
    for r in rows:
        name = r.get("intent") if isinstance(r, dict) else None
        by_intent[str(name)] = by_intent.get(str(name), 0) + 1
    declared = sorted(i["intent"] for i in intents if isinstance(i, dict) and i.get("declared") is True and isinstance(i.get("intent"), str))
    return {
        "reports": len(rows),
        "by_intent": dict(sorted(by_intent.items())),
        "declared": declared,
        "sha256": hashlib.sha256(raw).hexdigest(),
        "why": None,
    }


def cold_refusals(build: pathlib.Path, campaign: pathlib.Path, fingerprint: str | None) -> tuple[list[str], dict]:
    """**`--cold`: the build a release rests on ran every check, and every
    premise it holds was tried on this build** (spec-0151 §11). Every reason the
    tree is not that, and what was measured.

    - The build's proof ledger shows a kept check, shows no check at all, or is
      absent or of another manifest: a check kept from the store was not run on
      this build, and a ledger that is not this build's records nothing of it.
    - A premise whose green row was measured on another manifest: the trial key
      is narrower than the tree, so only a row measured on this manifest says
      the play held on this build (`delvec trial --all` after a cold build).
    """
    reasons: list[str] = []
    doc, why = read_proof_ledger(campaign, fingerprint)
    if doc is None:
        reasons.append(
            f"cold: {why} — a release rests on a build whose ledger shows every check run "
            "(`delvec build --cold`)"
        )
    elif doc["checks"] == 0:
        reasons.append("cold: the proof ledger records zero checks — a ledger that judged nothing proves nothing")
    elif doc["kept"] > 0:
        reasons.append(
            f"cold: the proof ledger shows {doc['kept']} of {doc['checks']} check(s) kept from the store, "
            "not run on this build — build it again with `delvec build --cold`"
        )
    checked = other = 0
    rows, raw, plays_why = read_plays_record(build)
    if rows is not None:
        ledger, _, _ = read_trial_ledger(campaign)
        for row in rows:
            pid = row.get("id")
            led = ledger.get(pid) if isinstance(pid, str) else None
            if led is None or led.get("verdict") != "green":
                continue
            checked += 1
            measured = led.get("measured") if isinstance(led.get("measured"), dict) else {}
            if measured.get("manifest_sha256") != fingerprint:
                other += 1
                reasons.append(
                    f"cold: premise `{pid}`: its green row was measured on manifest "
                    f"{str(measured.get('manifest_sha256'))[:12]}…, not this build's {(fingerprint or 'none')[:12]}… "
                    "— run `delvec trial --all` on this build"
                )
    return reasons, {
        "ledger_checks": None if doc is None else doc["checks"],
        "ledger_kept": None if doc is None else doc["kept"],
        "green_rows_read": checked,
        "green_rows_on_another_manifest": other,
    }



def refuse_unproven(reasons: list[str], subj: Subject, report: pathlib.Path | None) -> int:
    """Print the proof refusal (and append it to the report); exit 1."""
    lines = [
        f"staging-gate: REFUSED — `{subj.name}` is not proven completable on this build "
        f"({len(reasons)} reason(s)):",
        *[f"  {r}" for r in reasons],
        "  Run the ladder and the written-world comparison on THIS build "
        "(`validation/bot-run.sh`, `validation/world-save.sh`, `delvec written-world`, "
        "`tools/ci/check-written-world.py --record`, and `validation/branch-runs.sh` for a "
        "build that plans story worlds) and present the records, or "
        'override deliberately with `--stage-anyway "<reason>"`.',
    ]
    if any(r.startswith("premise") for r in reasons):
        lines.append(
            "  A premise is a play's word the build takes as true: it is cleared by a green trial at "
            "this build (`delvec trial <campaign> --build <tree>`). A red trial is repaired in the "
            "campaign, never by running it again, editing the ledger or the override above; a "
            "tried premise is tested from one state, not proven."
        )
    if any(r.startswith("cold:") for r in reasons):
        lines.append(
            "  `--cold` is the release's question: `delvec build --cold` runs every check, then "
            "`delvec trial --all` tries every play on that build. A playtest's staging does not pass `--cold`."
        )
    if report is not None and report.is_file():
        with report.open("a", encoding="utf-8") as f:
            f.write("\n## REFUSED — not proven completable\n\n" + "\n".join(f"- {r}" for r in reasons) + "\n")
    print("\n".join(lines), file=sys.stderr)
    return 1


def write_admission(
    path: pathlib.Path,
    subj: Subject,
    results: list[dict],
    fingerprint: str,
    ledger_digest: str,
    override: dict | None,
    proven: dict | None = None,
) -> None:
    """Mint the token the owner-facing paths require.

    The token is not a receipt that the gate ran — it is a statement about ONE
    build tree. It carries the fingerprint so a verifier can refuse a token
    minted for a different build, which is what stops the obvious bypass: run
    the gate green on some tree, then serve another.
    """
    reds = [r for r in results if r["verdict"] in RED_VERDICTS]
    inap = [r for r in results if r["verdict"] == "INAPPLICABLE"]
    doc = {
        # Sorts first under `sort_keys`, so the marker is inside the header read
        # `is_gate_artifact` makes. The token is the one gate artifact that has
        # to live inside the measured tree, and it is not evidence about it.
        GATE_ARTIFACT_KEY: True,
        "schema": 1,
        "campaign": subj.name,
        "build_fingerprint": fingerprint,
        "ledger_digest": ledger_digest,
        "findings_total": len(results),
        "red_count": len(reds),
        "reds": [{"id": r["id"], "verdict": r["verdict"]} for r in reds],
        # A pass is not coverage. Every class whose objects this campaign
        # contains none of is named here, so the verifier can say at boot what
        # the session cannot meet and the round summary can list it. Absence of
        # an optional surface stops the build for nobody; going unsaid is what
        # it must never do.
        "inapplicable_count": len(inap),
        "inapplicable": [r["id"] for r in inap],
        "overridden": override is not None,
        "override": override,
        # What the two machine proofs established on this build, each with the
        # hash of the record it was read from.
        "proven": proven,
    }
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(doc, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def pack_statement_refusal(build: pathlib.Path) -> str | None:
    """spec-0084 §4.3 / §11: every serving script reads `manifest.json`'s
    `resource_pack_overrides_vanilla` to know what the pack it serves carries,
    so a build whose manifest does not state it — or states it falsely — is a
    pack nobody can serve correctly. The statement is held to the zip itself:
    true exactly when the archive holds an `assets/minecraft/` entry.

    `None` when there is no pack, or the statement is present and true to the
    archive; otherwise the refusal, naming spec-0084."""
    pack = build / "resourcepack.zip"
    if not pack.is_file():
        return None
    try:
        manifest = json.loads((build / "manifest.json").read_text(encoding="utf-8"))
    except (OSError, ValueError) as e:
        return f"the build ships resourcepack.zip and its manifest.json cannot be read ({e})"
    stated = manifest.get("resource_pack_overrides_vanilla")
    if not isinstance(stated, bool):
        return (
            "the build ships resourcepack.zip and manifest.json does not state "
            "`resource_pack_overrides_vanilla` — every script that serves the pack reads "
            "it (spec-0084 §4.2); rebuild with an engine that writes it"
        )
    try:
        with zipfile.ZipFile(pack) as z:
            actual = any(n.startswith("assets/minecraft/") for n in z.namelist())
    except (OSError, zipfile.BadZipFile) as e:
        return f"resourcepack.zip is not a readable archive ({e})"
    if stated != actual:
        return (
            f"manifest.json states resource_pack_overrides_vanilla={str(stated).lower()}, "
            f"and resourcepack.zip {'holds' if actual else 'holds no'} assets/minecraft/ "
            "entry — the statement every serving script reads is false (spec-0084 §4.2)"
        )
    return None


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--campaign", required=True, type=pathlib.Path)
    ap.add_argument("--build", required=True, type=pathlib.Path)
    ap.add_argument("--ledger", type=pathlib.Path, default=DEFAULT_LEDGER)
    ap.add_argument("--report", type=pathlib.Path)
    ap.add_argument("--json", dest="json_out", type=pathlib.Path)
    ap.add_argument(
        "--strict",
        action="store_true",
        help=(
            "also fail on the rows a DECLARATION excused — DECLARED-UNCOVERABLE "
            "(the absolute floor). A pre-detail blockout is refused with or "
            "without it. It does NOT add "
            "INAPPLICABLE: nothing declared that, the class measured zero "
            "across the design, and failing on it would restore 'resemble the "
            "campaigns we happened to test'."
        ),
    )
    ap.add_argument(
        "--admit",
        type=pathlib.Path,
        help=(
            "write the admission token here on a pass (default: "
            "<build>/staging-admission.json). The owner-facing paths refuse to "
            "serve a build whose token is absent, stale or for another tree."
        ),
    )
    ap.add_argument(
        "--run-report",
        type=pathlib.Path,
        help=(
            "the bot ladder's run-report.json for THIS build (validation/bot-run.sh; "
            "its build.manifest_sha256 must be this tree's). Required to admit."
        ),
    )
    ap.add_argument(
        "--written-world",
        type=pathlib.Path,
        help=(
            "the written-world record for THIS build (tools/ci/check-written-world.py "
            "--record, DW0955). Required to admit."
        ),
    )
    ap.add_argument(
        "--branch-runs",
        type=pathlib.Path,
        help=(
            "validation/branch-runs.sh's merged branch-runs.json for THIS build. "
            "Required to admit a build whose validation/branch-plan.json names a branch: "
            "every planned world walked to a pass on this build."
        ),
    )
    ap.add_argument(
        "--coverage-only",
        action="store_true",
        help=(
            "judge the ledger alone and write NO admission token: the question asked of "
            "a build nobody serves (tools/ci/check-gallery-stageable.py). Nothing it "
            "produces can stage a build."
        ),
    )
    ap.add_argument(
        "--stage-anyway",
        metavar="REASON",
        help=(
            "DELIBERATE OVERRIDE: admit the build whatever the gate refused "
            "(ledger reds, missing proofs, stand-ins, anything), printing every "
            "refusal overridden and recording them and REASON in the token."
        ),
    )
    ap.add_argument(
        "--cold",
        action="store_true",
        help=(
            "the release's question: refuse a build whose proof ledger "
            "(<campaign>/.out/proof-ledger.json) shows a kept check or is absent, "
            "and a premise whose green trial row was measured on another manifest. "
            "Staging for a playtest does not pass it."
        ),
    )
    ap.add_argument(
        "--acknowledge-red",
        type=int,
        metavar="N",
        help=(
            "optional with --stage-anyway: the number of red ledger findings you "
            "believe you are overriding; when given it must equal the real count."
        ),
    )
    args = ap.parse_args()

    if args.coverage_only and (args.stage_anyway is not None or args.admit is not None):
        print(
            "staging-gate: --coverage-only writes no admission token, so --admit and "
            "--stage-anyway mean nothing beside it",
            file=sys.stderr,
        )
        return 2

    if not args.campaign.is_dir():
        print(f"staging-gate: no campaign dir {args.campaign}", file=sys.stderr)
        return 2
    if not args.build.is_dir():
        print(f"staging-gate: no build tree {args.build}", file=sys.stderr)
        return 2
    override_reason = None
    overrides: list[str] = []
    if args.stage_anyway is not None:
        override_reason = args.stage_anyway.strip()
        if len(override_reason) < MIN_JUSTIFICATION:
            print(
                f"staging-gate: --stage-anyway needs a real reason "
                f"(≥{MIN_JUSTIFICATION} chars); got {len(override_reason)}",
                file=sys.stderr,
            )
            return 2
    # A look build ran no check: refused first, before anything of the build or
    # the ledger is read. `--stage-anyway` overrides it, and prints it.
    look_why = look_only_refusal(args.build)
    if look_why is not None and override_reason is None:
        stale = args.admit or (args.build / ADMISSION_NAME)
        if stale.is_file():
            stale.unlink()
        print(f"staging-gate: REFUSED — not stageable. {look_why}", file=sys.stderr)
        return 1
    if look_why is not None:
        overrides.append(f"not stageable: {look_why}")
    pack_refusal = pack_statement_refusal(args.build)
    if pack_refusal is not None:
        if override_reason is None:
            stale = args.admit or (args.build / ADMISSION_NAME)
            if stale.is_file():
                stale.unlink()
            print(f"staging-gate: REFUSED (spec-0084) — {pack_refusal}", file=sys.stderr)
            return 1
        overrides.append(f"resource pack statement (spec-0084): {pack_refusal}")
    for flag, dest in (
        ("--report", args.report),
        ("--json", args.json_out),
        ("--admit", args.admit),
    ):
        if dest is None or not _inside(dest, args.build):
            continue
        if flag == "--admit" and dest.resolve() == (args.build / ADMISSION_NAME).resolve():
            continue
        print(
            f"staging-gate: {flag} {dest} is INSIDE the build tree this gate "
            "measures — refused.",
            file=sys.stderr,
        )
        print(
            "  This report names every ledger row, which means it prints the "
            "strings the ledger's own probes search this tree for. A run after "
            "it lands counts it as evidence about the build, and the red count "
            "moves between the run that prints N and the run handed "
            "--acknowledge-red N.",
            file=sys.stderr,
        )
        print(
            f"  Write it beside the tree instead, e.g. {args.build.name}.gate/"
            f"{dest.name}. The only gate artifact this tree may hold is "
            f"{ADMISSION_NAME}, at the build root.",
            file=sys.stderr,
        )
        return 2
    try:
        doc = load_ledger(args.ledger)
    except (OSError, ValueError, json.JSONDecodeError) as e:
        print(f"staging-gate: {e}", file=sys.stderr)
        return 2

    eng = Engine()
    subj = Subject(args.campaign, args.build)
    for err in subj.parse_errors:
        print(f"staging-gate: unreadable stage file — {err}", file=sys.stderr)

    # A campaign is staged only once detailed. Refused before any row is
    # adjudicated, whatever `--strict` says; `--stage-anyway` overrides it.
    if subj.pre_detail:
        stale = args.admit or (args.build / ADMISSION_NAME)
        if stale.is_file():
            stale.unlink()
        why = (
            f"`{subj.name}` is a pre-detail blockout ({subj.blockout_witness()}). "
            "A campaign is staged only once detailed: the first time a player "
            "meets it is its finished first version, so a blockout is never "
            "handed to one, and a stand-in never ships. Detail every place "
            "(`delvec detail <campaign-dir> --all`), rebuild, and stage that "
            "build."
        )
        if override_reason is not None:
            overrides.append(f"not stageable: {why}")
        elif args.report:
            args.report.parent.mkdir(parents=True, exist_ok=True)
            args.report.write_text(
                f"<!-- {GATE_ARTIFACT_MARKER} -->\n# Staging gate — `{subj.name}`\n\n"
                f"**REFUSED — not stageable.** {why}\n",
                encoding="utf-8",
            )
        if override_reason is None:
            print(f"staging-gate: REFUSED — not stageable. {why}", file=sys.stderr)
            return 1

    # A test-level declaration stands only on a build compiled from it. A build
    # that disagrees with its source is not of this source, so it is refused
    # before any row is adjudicated; `--stage-anyway` overrides it.
    tl_why = test_level_refusal(subj)
    if tl_why is not None and override_reason is not None:
        overrides.append(f"not stageable: {tl_why}")
    elif tl_why is not None:
        stale = args.admit or (args.build / ADMISSION_NAME)
        if stale.is_file():
            stale.unlink()
        if args.report:
            args.report.parent.mkdir(parents=True, exist_ok=True)
            args.report.write_text(
                f"<!-- {GATE_ARTIFACT_MARKER} -->\n# Staging gate — `{subj.name}`\n\n"
                f"**REFUSED — not stageable.** {tl_why}\n",
                encoding="utf-8",
            )
        print(f"staging-gate: REFUSED — not stageable. {tl_why}", file=sys.stderr)
        return 1
    if subj.test_level_declared:
        print(
            f"staging-gate: `{subj.name}` is a declared test level, compiled from the "
            "declaration; a row whose class is a campaign that carries a design "
            "record measures it zero.",
            file=sys.stderr,
        )

    rows = [r for r in doc["findings"] if _applies(r, subj)]
    results = [adjudicate(r, eng, subj) for r in rows]

    report = render_report(doc, subj, results, args.strict)
    if args.report:
        args.report.parent.mkdir(parents=True, exist_ok=True)
        args.report.write_text(report, encoding="utf-8")
    else:
        print(report)
    if args.json_out:
        args.json_out.parent.mkdir(parents=True, exist_ok=True)
        args.json_out.write_text(
            json.dumps(
                {
                    GATE_ARTIFACT_KEY: True,
                    "campaign": subj.name,
                    "findings": results,
                },
                indent=2,
                sort_keys=True,
            )
            + "\n",
            encoding="utf-8",
        )

    fail = [r for r in results if r["verdict"] in RED_VERDICTS]
    if args.strict:
        fail += [r for r in results if r["verdict"] in EXEMPT_VERDICTS]

    admit_path = args.admit or (args.build / "staging-admission.json")
    fingerprint = build_fingerprint(args.build)
    ledger_digest = hashlib.sha256(args.ledger.read_bytes()).hexdigest()

    # A stale token must never survive a refusal: if this build was admitted
    # once and has since gone red, the old token is the bypass. A coverage-only
    # run admits nothing and judges no admission, so it leaves the tree alone.
    if admit_path.is_file() and not args.coverage_only:
        admit_path.unlink()

    if args.coverage_only and (fail or overrides):
        print(
            f"staging-gate: REFUSED — {len(fail)} of {len(results)} findings have no "
            f"live, binding check on `{subj.name}`",
            file=sys.stderr,
        )
        for r in fail:
            print(f"  {r['id']:<14} {r['verdict']:<16} {r['detail']}", file=sys.stderr)
        return 1

    if args.coverage_only:
        print(
            f"staging-gate: {subj.name} — all {len(results)} findings carry a live, binding "
            "check or a justified exemption (coverage only: no admission token written; a "
            "build is admitted only with its ladder and written-world records)",
            file=sys.stderr,
        )
        return 0

    if fail:
        print(
            f"staging-gate: REFUSED — {len(fail)} of {len(results)} findings have no "
            f"live, binding check on `{subj.name}`",
            file=sys.stderr,
        )
        for r in fail:
            print(f"  {r['id']:<14} {r['verdict']:<16} {r['detail']}", file=sys.stderr)
        if override_reason is None:
            print(
                "staging-gate: this build is NOT stageable. Fix the red list, or "
                "override deliberately:\n"
                '  --stage-anyway "<why this session needs a red build>"\n'
                f"  (optional guard that the red count is the one you read: "
                f"--acknowledge-red {len(fail)})",
                file=sys.stderr,
            )
            return 1
        if args.acknowledge_red is not None and args.acknowledge_red != len(fail):
            print(
                f"staging-gate: --acknowledge-red {args.acknowledge_red} does not "
                f"match the {len(fail)} red finding(s) above. The number moved "
                "since you last looked; read the list and try again.",
                file=sys.stderr,
            )
            return 2
        by_verdict: dict[str, list[str]] = {}
        for r in fail:
            by_verdict.setdefault(r["verdict"], []).append(r["id"])
        for verdict, ids in sorted(by_verdict.items()):
            overrides.append(f"ledger {verdict}: {', '.join(ids)}")

    if fingerprint is None:
        print(
            f"staging-gate: `{subj.name}`'s build tree has no manifest.json — it has "
            "no identity to bind an admission token to, so there is nothing to admit, "
            "override or not",
            file=sys.stderr,
        )
        return 2

    unproven, proven = proof_refusals(
        fingerprint, args.run_report, args.written_world, args.build, args.branch_runs, args.campaign
    )
    # What the build's own checks left: how many ran and were kept, and the
    # craft reports by intent. Carried in the token; a report refuses nothing.
    proven["checks"] = checks_record(args.campaign, fingerprint)
    proven["craft"] = craft_record(args.build)
    proven["cold"] = args.cold
    if args.cold:
        cold_reasons, cold_measured = cold_refusals(args.build, args.campaign, fingerprint)
        proven["cold_measured"] = cold_measured
        unproven = unproven + cold_reasons
    if unproven:
        if override_reason is None:
            return refuse_unproven(unproven, subj, args.report)
        overrides.extend(f"not proven completable: {r}" for r in unproven)

    if override_reason is not None and overrides:
        print("", file=sys.stderr)
        print("=" * 72, file=sys.stderr)
        print(
            f"OVERRIDE — staging `{subj.name}` over {len(overrides)} refusal(s).",
            file=sys.stderr,
        )
        print(f"Reason given: {override_reason}", file=sys.stderr)
        print("", file=sys.stderr)
        print("Refusals overridden:", file=sys.stderr)
        for line in overrides:
            print(f"  OVERRODE {line}", file=sys.stderr)
        print("", file=sys.stderr)
        print(
            "Anything the owner hits that one of these would have caught in this "
            "session is not a finding — it is this override.",
            file=sys.stderr,
        )
        print("=" * 72, file=sys.stderr)
        if args.report and args.report.is_file():
            with args.report.open("a", encoding="utf-8") as f:
                f.write(
                    "\n## OVERRIDDEN refusals (`--stage-anyway`)\n\n"
                    f"Reason: {override_reason}\n\n"
                    + "\n".join(f"- {o}" for o in overrides)
                    + "\n"
                )
        write_admission(
            admit_path,
            subj,
            results,
            fingerprint,
            ledger_digest,
            {
                "reason": override_reason,
                "acknowledged_red": args.acknowledge_red,
                "refusals": overrides,
            },
            proven,
        )
        print(f"staging-gate: admitted UNDER OVERRIDE -> {admit_path}", file=sys.stderr)
        return 0

    if override_reason is not None:
        print(
            "staging-gate: --stage-anyway given but the gate refused nothing; "
            "admitting normally, nothing was overridden",
            file=sys.stderr,
        )
    write_admission(admit_path, subj, results, fingerprint, ledger_digest, None, proven)
    print(
        f"staging-gate: {subj.name} is stageable — all {len(results)} findings carry a "
        f"live, binding check or a justified exemption; admitted -> {admit_path}",
        file=sys.stderr,
    )
    # A pass is admission, never coverage. Say what this build cannot exercise
    # in the same breath as the pass, or the number only lives in the token.
    n_inap = sum(1 for r in results if r["verdict"] == "INAPPLICABLE")
    if n_inap:
        print(
            f"staging-gate: {n_inap} of {len(results)} finding class(es) are "
            "INAPPLICABLE — this campaign declares none of their objects, so "
            "the session cannot meet them. Named in the token; carry them into "
            "the round summary.",
            file=sys.stderr,
        )
    return 0


def _applies(row: dict, subj: Subject) -> bool:
    """A finding is asked of every campaign by default.

    `scope: "campaign"` narrows a row to the campaign it was found on — used
    only where the defect genuinely cannot exist elsewhere (a content fact
    about one map). The default is deliberately the wide one: the whole lesson
    of the island is that a defect found on one campaign is a CLASS, and a
    ledger that quietly scoped every row to its birthplace would prove nothing
    about the next campaign — which is the only campaign that matters.
    """
    if row.get("scope") == "campaign":
        return row.get("campaign") == subj.name
    return True


if __name__ == "__main__":
    sys.exit(main())
