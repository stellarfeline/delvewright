#!/usr/bin/env bash
# spec-0005 tier-1 consistency gate: versions.toml is the single source of truth.
# This script FAILS (exit 1) if any Dockerfile / compose / workflow hardcodes a
# version, digest, or checksum that disagrees with the repo-root versions.toml.
#
# Design: values are read from versions.toml via Python's stdlib tomllib (no third-
# party deps; present on ubuntu-latest and any Python >= 3.11). The consumer files
# are then asserted against those values with plain grep — every check names the
# consumer it guards. Wired into CI tier 1 (.github/workflows/ci.yml).
#
# Run from anywhere:  bash validation/check-versions.sh
set -euo pipefail

# Resolve repo root from this script's location so it works from any CWD / in CI.
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
MANIFEST="$ROOT/versions.toml"
DELVE_DF="$ROOT/validation/Dockerfile.delve"
TOOL_DF="$ROOT/validation/Dockerfile.toolserver"
COMPOSE="$ROOT/validation/compose.yaml"
HARNESS_PKG="$ROOT/harness/package.json"
CI_WF="$ROOT/.github/workflows/ci.yml"
ENGINE_RELEASE_WF="$ROOT/.github/workflows/engine-release.yml"
ISSUE_KIND_WF="$ROOT/.github/workflows/issue-kind.yml"
SKIN_REQ="$ROOT/tools/creator/skin/requirements.txt"
SKIN_PYPROJECT="$ROOT/tools/creator/skin/pyproject.toml"
SKIN_CATALOG="$ROOT/tools/creator/skin/delve_skin/catalog.py"
DELVEC_CARGO="$ROOT/crates/delvec/Cargo.toml"
BOOTSTRAP_SH="$ROOT/validation/server-bootstrap-cache.sh"

[ -f "$MANIFEST" ] || { echo "FATAL: $MANIFEST not found"; exit 2; }

# --- pull every value we assert on out of the manifest in one shot --------------
eval "$(python3 - "$MANIFEST" <<'PY'
import sys, tomllib
sys.stdout.reconfigure(newline="\n")  # CRLF-proof: tools/ci/check-python-shell-newlines.py
d = tomllib.load(open(sys.argv[1], "rb"))
def emit(k, v): print(f'{k}={v!r}'.replace("'", '"'))
emit("MC_VERSION",        d["minecraft"]["version"])
emit("SERVER_SHA256",     d["minecraft"]["server_jar_sha256"])
emit("BASE_DIGEST",       d["images"]["base"]["digest"])          # sha256:...
emit("TOOL_DIGEST",       d["images"]["toolserver"]["digest"])
emit("TOOL_TAG",          d["images"]["toolserver"]["tag"])
emit("PACK_SERVER_REF",   d["images"]["pack_server"]["repo"] + ":" + d["images"]["pack_server"]["tag"] + "@" + d["images"]["pack_server"]["digest"])
emit("PACK_SERVER_DIGEST", d["images"]["pack_server"]["digest"])
emit("FABRIC_LOADER",     d["fabric"]["loader_version"])
emit("FABRIC_LAUNCHER",   d["fabric"]["launcher_version"])
emit("FABRIC_API_SHA1",   d["fabric"]["api_sha1"])
emit("PACKTEST_VERSION",  d["packtest"]["version"])
emit("PACKTEST_SHA1",     d["packtest"]["sha1"])
emit("MINEFLAYER",        d["harness"]["mineflayer"])
emit("CONTENT_REPO",      d["content"]["repo"])   # spec-0007 pinned content repo
emit("CONTENT_SHA",       d["content"]["sha"])
emit("NUCLEATION_VERSION", d["render"]["nucleation_version"])   # spec-0007 render layer
emit("LUMENWRIGHT_VERSION", d["render"]["lumenwright_version"])
emit("LUMENWRIGHT_LICENSE",  d["render"]["lumenwright_license"])
emit("DEEPSLATE_VERSION", d["render"]["deepslate_version"])
emit("GL_MATRIX_VERSION", d["render"]["gl_matrix_version"])
emit("ESBUILD_VERSION",   d["render"]["esbuild_version"])
emit("DEEPSLATE_BUNDLE",  d["render"]["deepslate_bundle"])
emit("DEEPSLATE_SHA256",  d["render"]["deepslate_bundle_sha256"])
emit("NODE_VERSION",         d["ci"]["node_version"])
emit("PYTHON_TOOLS_VERSION", d["ci"]["python_tools_version"])
emit("PYTHON_MECHA_VERSION", d["ci"]["python_mecha_version"])
emit("MECHA_VERSION",        d["ci"]["mecha_version"])
emit("MECHA_REQUIRES_PYTHON", d["ci"]["mecha_requires_python"])
emit("MECHA_REQUIRES_BEET",   d["ci"]["mecha_requires_beet"])
emit("BEET_VERSION",         d["ci"]["beet_version"])
emit("PYTEST_VERSION",       d["ci"]["pytest_version"])
emit("NEXTEST_VERSION",      d["ci"]["nextest_version"])
emit("LLVM_COV_VERSION",     d["ci"]["llvm_cov_version"])
emit("MUTANTS_VERSION",      d["ci"]["mutants_version"])
emit("SKILLS_REF_VERSION",   d["ci"]["skills_ref_version"])
emit("CLAUDE_CODE_VERSION",  d["ci"]["claude_code_version"])
emit("SKINPY_EXTENDED",      d["skin"]["skinpy_extended"])
emit("SKIN_NUMPY",           d["skin"]["numpy"])
emit("SKIN_PILLOW",          d["skin"]["pillow"])
PY
)"

fails=0
pass() { printf '  ok   %s\n' "$1"; }
fail() { printf '  FAIL %s\n' "$1"; fails=$((fails+1)); }

# Assert the manifest value is present in a file.
want_in() { # <label> <value> <file>
  if grep -qF -- "$2" "$3"; then pass "$1 ($2 in ${3##*/})"
  else fail "$1: expected '$2' in ${3##*/} but it is absent"; fi
}

# Assert NO conflicting variant of a token appears. <label> <regex> <good> <file...>
no_conflict() { # <label> <extended-regex> <expected> <file>...
  local label="$1" re="$2" good="$3"; shift 3
  local bad
  bad="$(grep -hoE "$re" "$@" 2>/dev/null | grep -vxF "$good" | sort -u || true)"
  if [ -n "$bad" ]; then
    fail "$label: found value(s) disagreeing with manifest '$good': $(echo "$bad" | tr '\n' ' ')"
  else pass "$label (no conflicting values; manifest=$good)"; fi
}

echo "== Minecraft version =="
want_in "MC version -> Dockerfile.delve"      "$MC_VERSION" "$DELVE_DF"
want_in "MC version -> Dockerfile.toolserver" "$MC_VERSION" "$TOOL_DF"
want_in "MC version -> compose"               "$MC_VERSION" "$COMPOSE"
# Any 1.21.x literal in a consumer must be exactly the pinned version.
no_conflict "MC version (no drift)" '1\.21\.[0-9]+' "$MC_VERSION" "$DELVE_DF" "$TOOL_DF" "$COMPOSE"

echo "== Image digests =="
# Every sha256:<64hex> literal in the image consumers must be a manifest digest
# (base or toolserver) — anything else is drift.
stray="$(grep -hoE 'sha256:[0-9a-f]{64}' "$DELVE_DF" "$TOOL_DF" "$COMPOSE" 2>/dev/null | grep -vxF "$BASE_DIGEST" | grep -vxF "$TOOL_DIGEST" | grep -vxF "$PACK_SERVER_DIGEST" | sort -u || true)"
if [ -n "$stray" ]; then fail "image digests (no stray digest): unknown digest(s): $(echo "$stray" | tr '\n' ' ')"
else pass "image digests (no stray digest)"; fi
want_in "base digest -> Dockerfile.delve"      "$BASE_DIGEST" "$DELVE_DF"
want_in "base digest -> Dockerfile.toolserver" "$BASE_DIGEST" "$TOOL_DF"

echo "== Fabric / PackTest (toolserver pre-bake) =="
want_in "fabric loader -> Dockerfile.toolserver" "$FABRIC_LOADER"   "$TOOL_DF"
want_in "fabric API sha1 -> Dockerfile.toolserver" "$FABRIC_API_SHA1" "$TOOL_DF"
want_in "packtest sha1 -> Dockerfile.toolserver"   "$PACKTEST_SHA1"   "$TOOL_DF"
# compose pins the toolserver by its manifest digest (spec-0005).
want_in "toolserver digest -> compose" "$TOOL_DIGEST" "$COMPOSE"
# The pack sidecar (spec-0084 §11) by its full pinned reference, in both places
# a server is started beside it.
want_in "pack server -> compose" "$PACK_SERVER_REF" "$COMPOSE"
want_in "pack server -> playtest-server.sh" "$PACK_SERVER_REF" "$ROOT/tools/creator/playtest-server.sh"

echo "== Trial instrument (spec-0149 §8) =="
# A trial's verdict is keyed by the instrument it ran on, named by content in
# `compiler::trial::INSTRUMENT`; each of its four pins is the manifest's.
TRIAL_RS="$ROOT/crates/delvec/src/compiler/trial/mod.rs"
want_in "MC version -> trial instrument"         "minecraft: \"$MC_VERSION\""             "$TRIAL_RS"
want_in "server jar sha256 -> trial instrument"  "server_jar_sha256: \"$SERVER_SHA256\""  "$TRIAL_RS"
want_in "toolserver digest -> trial instrument"  "toolserver_image: \"$TOOL_DIGEST\""     "$TRIAL_RS"
want_in "packtest version -> trial instrument"   "packtest: \"$PACKTEST_VERSION\""        "$TRIAL_RS"
# ...and the Fabric LAUNCHER by name. Left at itzg's `LATEST` default this
# is a meta.fabricmc.net request on every boot of an already-provisioned image — six
# per `tier 2` run, each its own chance to red a required check.
want_in "fabric launcher -> compose" "$FABRIC_LAUNCHER" "$COMPOSE"

echo "== Harness =="
want_in "mineflayer -> harness/package.json" "$MINEFLAYER" "$HARNESS_PKG"

echo "== Content repo pin (spec-0007 [content]) =="
# The prefab library + campaign sources live in the pinned content repo; CI
# (.github/actions/checkout-content) checks it out at this SHA and the compiler
# stamps it into manifest.json. Guard the shape so a malformed pin fails tier 1
# rather than at checkout/build time.
# Shape tests use bash's own `=~`, never `printf | grep -q`: grep exits at the
# match and SIGPIPEs printf, which `pipefail` reads as NO MATCH — a well-formed
# pin would fail its own guard (tools/ci/check-shell-pipe-shortcircuit.py).
if [[ $CONTENT_REPO =~ ^[A-Za-z0-9._-]+/[A-Za-z0-9._-]+$ ]]; then
  pass "content.repo is a valid owner/name ($CONTENT_REPO)"
else
  fail "content.repo '$CONTENT_REPO' is not a valid GitHub owner/name slug"
fi
# A pinned commit must be a full 40-hex SHA (determinism: ADR-0006). "unpinned" or
# a short/branch ref is a mistake — CI would build against a moving target.
if [[ $CONTENT_SHA =~ ^[0-9a-f]{40}$ ]]; then
  pass "content.sha is a full 40-hex commit ($CONTENT_SHA)"
else
  fail "content.sha '$CONTENT_SHA' is not a full 40-hex commit SHA"
fi

echo "== Render layer ([render], spec-0007) =="
# Nucleation comes from crates.io at EXACTLY this version (ADR-0023 §5): the
# render crate's requirement is `=<version>`, and a version is three numbers.
if [[ $NUCLEATION_VERSION =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  pass "render.nucleation_version is an exact semver ($NUCLEATION_VERSION)"
else
  fail "render.nucleation_version '$NUCLEATION_VERSION' is not an exact x.y.z version"
fi
if [ -f "$DELVEC_CARGO" ]; then
  want_in "nucleation =version -> crates/delvec/Cargo.toml" "nucleation = { version = \"=$NUCLEATION_VERSION\"" "$DELVEC_CARGO"
else
  fail "crates/delvec/Cargo.toml missing (cannot verify the render dep pin)"
fi
# deepslate is BUNDLED, unlike every other renderer here, so the pin has to bind
# to the bytes rather than to a version string: the page carries the renderer
# inline, and a hand-edited or silently-rebuilt bundle would ship a different
# renderer under the same declared version. Every consumer of the three npm pins
# is the build script, and the fourth check is the digest of what it produced.
DEEPSLATE_BUILDER="$ROOT/tools/maintenance/build-deepslate-bundle.sh"
if [ -f "$DEEPSLATE_BUILDER" ]; then
  want_in "deepslate version -> tools/maintenance/build-deepslate-bundle.sh" "\"$DEEPSLATE_VERSION\"" "$DEEPSLATE_BUILDER"
  want_in "gl-matrix version -> tools/maintenance/build-deepslate-bundle.sh" "\"$GL_MATRIX_VERSION\"" "$DEEPSLATE_BUILDER"
  want_in "esbuild version -> tools/maintenance/build-deepslate-bundle.sh"   "\"$ESBUILD_VERSION\"" "$DEEPSLATE_BUILDER"
else
  fail "tools/maintenance/build-deepslate-bundle.sh missing (cannot verify the bundled renderer pins)"
fi
if [ -f "$ROOT/$DEEPSLATE_BUNDLE" ]; then
  got="$(shasum -a 256 < "$ROOT/$DEEPSLATE_BUNDLE" | cut -d' ' -f1)"
  if [ "$got" = "$DEEPSLATE_SHA256" ]; then
    pass "deepslate bundle digest matches the manifest ($DEEPSLATE_SHA256)"
  else
    fail "deepslate bundle digest is $got but the manifest pins $DEEPSLATE_SHA256 — rebuild with tools/maintenance/build-deepslate-bundle.sh and update versions.toml in the same commit"
  fi
  # The local patch, asserted on the shipped bytes. Unpatched, every banner and
  # shield in every page renders as the missing-texture checker and says nothing.
  if grep -qF 'entity/banner/banner_base' "$ROOT/$DEEPSLATE_BUNDLE"; then
    fail "the vendored deepslate bundle still asks for entity/banner/banner_base, a path no Minecraft version ships"
  else
    pass "the vendored deepslate bundle carries the banner/shield texture-id patch"
  fi
else
  fail "$DEEPSLATE_BUNDLE missing (the review page has no renderer to embed)"
fi

# Lumenwright draws every frame, linked as a library (spec-0112 §6.2), from
# crates.io at EXACTLY this version (ADR-0023 §5, as Nucleation), and that
# version is ONE number — the manifest's `=` requirement, the pin here, and the
# version the binary states on every frame (`frames::RENDERER_VERSION`). A git,
# path or ranged requirement names no single published source, so the
# manifest is parsed rather than grepped.
if [[ $LUMENWRIGHT_VERSION =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  pass "render.lumenwright_version is an exact semver ($LUMENWRIGHT_VERSION)"
else
  fail "render.lumenwright_version '$LUMENWRIGHT_VERSION' is not an exact x.y.z version"
fi
if [ -f "$DELVEC_CARGO" ]; then
  LW_DEP="$(python3 - "$DELVEC_CARGO" <<'PY'
import sys, tomllib
sys.stdout.reconfigure(newline="\n")
dep = tomllib.load(open(sys.argv[1], "rb")).get("dependencies", {}).get("lumenwright")
if not isinstance(dep, dict):
    print("absent")
else:
    source = "git" if "git" in dep else ("path" if "path" in dep else "registry")
    print(str(dep.get("version", "-")) + " " + str(dep.get("default-features", "")) + " " + ",".join(dep.get("features", [])) + " " + source)
PY
)"
  read -r LW_REQ LW_DEFAULTS LW_FEATURES LW_SOURCE <<<"$LW_DEP"
  if [ "$LW_DEP" = "absent" ]; then
    fail "crates/delvec/Cargo.toml declares no \`lumenwright\` dependency table"
  elif [ "$LW_SOURCE" != "registry" ]; then
    fail "crates/delvec/Cargo.toml names lumenwright by \`$LW_SOURCE\`: a crate with a git or path dependency cannot be published; name it by \`version = \"=$LUMENWRIGHT_VERSION\"\`"
  elif [ "$LW_REQ" = "=$LUMENWRIGHT_VERSION" ]; then
    pass "lumenwright =version -> crates/delvec/Cargo.toml ($LW_REQ)"
  else
    fail "crates/delvec/Cargo.toml requires lumenwright '$LW_REQ', not render.lumenwright_version '=$LUMENWRIGHT_VERSION'"
  fi
  if [ "$LW_DEFAULTS" = "False" ] && [ "$LW_FEATURES" = "gpu" ]; then
    pass "lumenwright is taken with default-features = false, features = [\"gpu\"]"
  else
    fail "crates/delvec/Cargo.toml takes lumenwright with default-features '$LW_DEFAULTS' and features '$LW_FEATURES', not false and [\"gpu\"]"
  fi
else
  fail "crates/delvec/Cargo.toml missing (cannot verify the lumenwright pin)"
fi
FRAMES_RS="$ROOT/crates/delvec/src/compiler/view/frames.rs"
if [ -f "$FRAMES_RS" ] && grep -qF "pub const RENDERER_VERSION: &str = \"$LUMENWRIGHT_VERSION\";" "$FRAMES_RS"; then
  pass "frames::RENDERER_VERSION == render.lumenwright_version"
else
  fail "frames::RENDERER_VERSION in crates/delvec/src/compiler/view/frames.rs does not state render.lumenwright_version '$LUMENWRIGHT_VERSION' — every frame would name a renderer versions.toml does not pin"
fi
if [ "$LUMENWRIGHT_LICENSE" = "GPL-3.0-or-later" ]; then
  pass "render.lumenwright_license is GPL-3.0-or-later"
else
  fail "render.lumenwright_license '$LUMENWRIGHT_LICENSE' is not the licence Lumenwright's LICENSE states (GPL-3.0-or-later)"
fi

echo "== Engine release line ([engine], ADR-0016 / ADR-0017 / ADR-0023) =="
# ADR-0016 requires four numbers to be ONE number: the version compiled into the
# binary, the git tag, the crates.io version, and the window the `/new-delve`
# skill declares — and ADR-0025 puts one crate, `delvec`, on that one number. Here
# they are bound; `.github/workflows/engine-release.yml` binds the git tag at release time
# (it cannot be checked from a working tree), and the skill's window is bound in
# the campaigns repository, by `tools/check-skill-version.py` there — the page
# lives with the creator who clones that repository (ADR-0014), and a gate over a
# page this repository does not carry would bind to nothing.
#
# Cargo manifests are parsed with tomllib rather than grepped: `name = ` and
# `version = ` occur inside dependency tables and inside comments, and a gate
# that matches the wrong line is worse than no gate.
# NOT `$(python3 - <<'PY' ... PY)`: macOS ships bash 3.2, whose command-
# substitution parser scans the heredoc body for backticks and parentheses even
# when the heredoc is QUOTED — so a backtick in a Python comment inside `$( )`
# is a syntax error reported at a line ~130 further down, in code that never
# changed. Measured 2026-08-06. Redirecting to a file keeps the heredoc out of a
# command substitution entirely, which makes the trap stop existing rather than
# leaving the next editor to rediscover it.
eng_report_file="$(mktemp)"
python3 - "$MANIFEST" "$ROOT" > "$eng_report_file" <<'PY'
import sys, tomllib
sys.stdout.reconfigure(newline="\n")  # CRLF-proof: tools/ci/check-python-shell-newlines.py
from pathlib import Path

manifest, root = Path(sys.argv[1]), Path(sys.argv[2])
e = tomllib.load(manifest.open("rb"))["engine"]
out = []
def ok(msg):   out.append(("ok", msg))
def bad(msg):  out.append(("FAIL", msg))

ws_manifest = tomllib.load((root / "Cargo.toml").open("rb"))
ws = ws_manifest["workspace"]
ws_pkg = ws.get("package", {})
ws_deps = ws.get("dependencies", {})
dsl = tomllib.load((root / "crates/dsl/Cargo.toml").open("rb"))

def load_member(m):
    return tomllib.load((root / m / "Cargo.toml").open("rb"))

def resolved(pkg, key):
    """A `[package]` field, followed through `key.workspace = true`."""
    v = pkg.get(key)
    if isinstance(v, dict) and v.get("workspace") is True:
        return ws_pkg.get(key, "<workspace.package has no %s>" % key)
    return v

members = {m: load_member(m) for m in ws["members"]}
by_name = {mani["package"]["name"]: (m, mani) for m, mani in members.items()}
# 0. The publish set is exactly the format crate, then the engine, in that
#    order (ADR-0025). A third name here is a third crate, which is refused.
publish_set = list(e["crates"])
(ok if publish_set == [e["dsl_crate"], e["crate"]] else bad)(
    f"[engine].crates == [dsl_crate, crate] in publish order (found: {publish_set})")
engine_names = [n for n in publish_set if n != e["dsl_crate"]]

# 1. The engine version line is ONE literal: `[workspace.package] version`,
#    inherited by the engine crate (ADR-0025). The DSL crate keeps its own.
(ok if ws_pkg.get("version") == e["version"] else bad)(
    f"root Cargo.toml [workspace.package] version {ws_pkg.get('version')!r} (manifest: {e['version']!r})")
for name in engine_names:
    if name not in by_name:
        bad(f"versions.toml names {name!r}, which is not a workspace member")
        continue
    m, mani = by_name[name]
    got_ver = resolved(mani["package"], "version")
    (ok if got_ver == e["version"] else bad)(
        f"{name} version {got_ver!r} (manifest: {e['version']!r}; inherit it: `version.workspace = true`)")
got_name, got_ver = dsl["package"]["name"], dsl["package"]["version"]
(ok if got_name == e["dsl_crate"] else bad)(f"dsl package name {got_name!r} (manifest: {e['dsl_crate']!r})")
(ok if got_ver == e["dsl_crate_version"] else bad)(f"dsl package version {got_ver!r} (manifest: {e['dsl_crate_version']!r})")
# The DSL crate's version IS the format's number, and the envelope now READS it
# (`env!("CARGO_PKG_VERSION")`) instead of restating it. So there is no second
# literal to hold equal — what is asserted is the DERIVATION, which is stronger:
# a literal put back here would be a second authority, and a bump would have to
# find it.
import re as _re0
env_src = (root / "crates/dsl/src/envelope.rs").read_text(encoding="utf-8")
derived = _re0.search(
    r'pub\s+const\s+DSL_VERSION\s*:\s*&str\s*=\s*env!\("CARGO_PKG_VERSION"\)\s*;', env_src)
(ok if derived else bad)(
    "envelope DSL_VERSION is derived from the crate's own package version "
    '(`env!("CARGO_PKG_VERSION")`), so no Rust source restates it')
stray = _re0.search(r'pub\s+const\s+DSL_VERSION\s*:\s*&str\s*=\s*"', env_src)
(ok if not stray else bad)(
    "envelope states no DSL_VERSION literal (a literal is a second authority)")

# 2. The one binary: the `delvec` package carries exactly one `[[bin]]` named
#    `delvec`, and no other member carries any (ADR-0023 §3).
bins = []
for m, mani in members.items():
    for b in mani.get("bin", []):
        bins.append((mani["package"]["name"], b.get("name")))
(ok if bins == [(e["crate"], "delvec")] else bad)(
    f"exactly one [[bin]] in the workspace, `delvec` in package {e['crate']!r} (found: {bins})")

# 3. The engine's library target is the package's own name: every `use` path
#    in the binary and the tests spells `delvec::…` (ADR-0025).
_, engine = by_name.get(e["crate"], (None, {}))
lib_name = engine.get("lib", {}).get("name")
(ok if lib_name == e["crate"] else bad)(
    f"{e['crate']} lib target name {lib_name!r} (must be {e['crate']!r})")

# 4. Every in-tree dependency is declared ONCE, in `[workspace.dependencies]`,
#    with the `=` requirement that is the only binding left once `path` is
#    stripped on publish — the DSL crate's own `dsl_crate_req`; nothing depends
#    on the engine crate, so it has no entry. A member manifest may name a
#    sibling only as `name.workspace = true`.
n_req = 0
for name in [n for n in publish_set if n != e["crate"]]:
    spec = ws_deps.get(name)
    want = e["dsl_crate_req"] if name == e["dsl_crate"] else f"={e['version']}"
    req = spec.get("version") if isinstance(spec, dict) else None
    n_req += 1
    (ok if req == want else bad)(f"[workspace.dependencies] {name} = {req!r} (manifest: {want!r})")
stray = []
for m, mani in members.items():
    for key, tbl in mani.items():
        if "dependencies" not in key or not isinstance(tbl, dict):
            continue
        for dep, spec in tbl.items():
            if dep in by_name and not (isinstance(spec, dict) and spec.get("workspace") is True):
                stray.append(f"{m}: [{key}] {dep}")
(ok if not stray else bad)(
    "every in-tree dependency of every member goes through [workspace.dependencies]"
    if not stray else f"in-tree dependencies declared outside [workspace.dependencies]: {stray}")

# 5. Publishability inventory, in BOTH directions (ADR-0025): every member
#    under `crates/` is one of the two names versions.toml publishes and is
#    publishable, both names are members, and the root excludes nothing under
#    `crates/`. A third crate is refused here by name — the decision is taken:
#    a feature adds a module to `delvec`. Without this a crate added beside the
#    two would be swept onto crates.io by the first `--workspace` anything,
#    irreversibly — or, with `publish = false`, would silently leave the binary
#    with a dependency `cargo install delvec` cannot resolve.
publishable = set(publish_set)
n_pub = 0
for m, mani in members.items():
    name, flag = mani["package"]["name"], mani["package"].get("publish", True)
    if name in publishable:
        n_pub += 1
        (ok if flag is not False else bad)(f"{name} is publishable")
    else:
        bad(f"{name} ({m}) is a workspace member versions.toml [engine].crates does not name — a third crate is refused (ADR-0025): add a module to delvec")
missing = publishable - set(by_name)
if missing:
    bad(f"versions.toml names crate(s) that are not workspace members: {sorted(missing)}")
excluded = [x for x in ws.get("exclude", []) if x.startswith("crates/")]
(ok if not excluded else bad)(
    "the root workspace excludes nothing under crates/" if not excluded else f"root Cargo.toml excludes {excluded} — every crate is a member (ADR-0023 §5)")
ok(f"publish inventory: {len(members)} member(s) = {n_pub} publishable, {len(publishable)} named in versions.toml, {n_req} workspace requirement(s) bound")

# 6. `rust-version` in a published manifest is a promise to a stranger running
#    `cargo install`. It must be the toolchain this repo actually builds on, not
#    a looser number nobody has tested — inherited by every engine crate from
#    `[workspace.package]`, and stated by the DSL crate itself.
toolchain = tomllib.load((root / "rust-toolchain.toml").open("rb"))["toolchain"]["channel"]
(ok if toolchain == e["rust_toolchain"] else bad)(
    f"rust-toolchain.toml channel {toolchain!r} (manifest: {e['rust_toolchain']!r})")
(ok if ws_pkg.get("rust-version") == e["rust_toolchain"] else bad)(
    f"[workspace.package] rust-version {ws_pkg.get('rust-version')!r} (manifest: {e['rust_toolchain']!r})")
for name in engine_names:
    if name in by_name:
        rv = resolved(by_name[name][1]["package"], "rust-version")
        (ok if rv == e["rust_toolchain"] else bad)(f"{name} rust-version {rv!r} (manifest: {e['rust_toolchain']!r})")
rv = dsl["package"].get("rust-version")
(ok if rv == e["rust_toolchain"] else bad)(f"dsl rust-version {rv!r} (manifest: {e['rust_toolchain']!r})")

# 7. The release matrix and the shelf must be the same set, both directions —
#    a target in versions.toml with no matrix row is a promised binary nobody
#    builds; a matrix row with no manifest line is a binary nobody declared.
wf = (root / ".github/workflows/engine-release.yml").read_text(encoding="utf-8")
declared = set(e["targets"])
in_matrix = {t for t in declared if f"target: {t}," in wf}
stray = set()
import re as _re
for m in _re.finditer(r"target:\s*([A-Za-z0-9_.-]+),", wf):
    stray.add(m.group(1))
if not declared:
    bad("[engine].targets is empty — the shelf would bind to nothing")
elif in_matrix == declared and stray == declared:
    ok(f"release matrix == [engine].targets ({len(declared)} target(s))")
else:
    bad(f"release matrix {sorted(stray)} != [engine].targets {sorted(declared)}")
# Linux targets are gnu (ADR-0023 §4): a static target back on the shelf would
# silently drop the GPU arms' Vulkan loader again.
non_gnu = sorted(t for t in declared if "linux" in t and not t.endswith("-linux-gnu"))
(ok if not non_gnu else bad)(
    "every Linux shelf target is gnu" if not non_gnu else f"non-gnu Linux target(s) on the shelf: {non_gnu}")

# 8. The build script must hold no COPY of the shelf — the way a consumer cannot
#    drift from the manifest is to carry nothing (same rule as the server-jar
#    bootstrap below).
script = (root / "tools/ci/build-release-binaries.sh").read_text(encoding="utf-8")
code = "\n".join(l for l in script.splitlines() if not l.lstrip().startswith("#"))
hard = sorted(t for t in declared if t in code)
(ok if not hard else bad)(
    "tools/ci/build-release-binaries.sh hardcodes no target triple"
    if not hard else
    f"tools/ci/build-release-binaries.sh hardcodes {hard} — read them from versions.toml")

# 9. The release's per-Linux-target runner IMAGE and the standing CI gate that
#    stands in for it must name the same one (release run 34069406209, v1.2.0:
#    the CI job passed on `ubuntu-latest` — a newer stdlib `tomllib` than either
#    named image ships — while both release Linux jobs failed on the images
#    they actually name; the pair shared no runner).
linux_runners = e.get("linux_runners", {})
if not linux_runners:
    bad("[engine].linux_runners is empty — the release/CI Linux runner binding checks nothing")
else:
    pairs = dict(_re.findall(r"target:\s*([A-Za-z0-9_.-]+),\s*runner:\s*([A-Za-z0-9_.-]+)\s*\}", wf))
    mismatch = [f"{t}: matrix names {pairs.get(t)!r} (manifest: {want!r})"
                for t, want in linux_runners.items() if pairs.get(t) != want]
    (ok if not mismatch else bad)(
        f"engine-release.yml matrix runner == [engine.linux_runners] for {len(linux_runners)} Linux target(s)"
        if not mismatch else f"engine-release.yml linux runner mismatch: {mismatch}")

    # ci.yml's cross-build shelf job is ONE job, so it names one image — the
    # x86_64 entry, because `--check-only` never links and the host's CPU
    # architecture is not what the failing class of bug turned on.
    ci_wf = (root / ".github/workflows/ci.yml").read_text(encoding="utf-8")
    job_match = _re.search(r"\n  engine-shelf:\n(.*?)(?=\n  [A-Za-z][A-Za-z0-9_-]*:\n)", ci_wf, _re.S)
    shelf_block = job_match.group(1) if job_match else ""
    runs_match = _re.search(r"runs-on:\s*([A-Za-z0-9_.-]+)", shelf_block)
    got_runs = runs_match.group(1) if runs_match else None
    want_runs = linux_runners.get("x86_64-unknown-linux-gnu")
    (ok if got_runs == want_runs and got_runs is not None else bad)(
        f"ci.yml engine-shelf runs-on == {want_runs!r} ([engine.linux_runners] x86_64 entry)"
        if got_runs == want_runs and got_runs is not None else
        f"ci.yml engine-shelf runs-on is {got_runs!r} (manifest [engine.linux_runners] x86_64 entry: {want_runs!r})")

for status, msg in out:
    print(f"{status}\t{msg}")
PY
while IFS=$'\t' read -r status msg; do
  [ -n "$status" ] || continue
  if [ "$status" = "ok" ]; then pass "$msg"; else fail "$msg"; fi
done < "$eng_report_file"
rm -f "$eng_report_file"

# Every occurrence of a keyed line in a file states the manifest value, and there
# are exactly as many as declared. PRESENCE IS NOT ENOUGH for this class: the
# drift it catches is one of five statements of a value moving while the rest sit
# still, and a `grep -q` reads that as agreement because it stops at the first
# one. The declared count is what makes a NEW site a decision rather than a
# detail — a sixth job selecting a toolchain reds here until somebody says so.
all_stated() { # <label> <extended-regex> <expected-literal> <expected-count> <file>
  local label="$1" re="$2" good="$3" want="$4" file="$5"
  local n bad
  n="$( { grep -oE "$re" "$file" || true; } | wc -l | tr -d ' ')"
  bad="$( { grep -oE "$re" "$file" || true; } | grep -vxF "$good" | sort -u || true)"
  if [ -n "$bad" ]; then
    fail "$label: ${file##*/} states $(echo "$bad" | tr '\n' ' ') where versions.toml says '$good'"
  elif [ "$n" != "$want" ]; then
    fail "$label: ${file##*/} carries $n occurrence(s) and $want are declared — a new site for a pinned toolchain is a decision, not a detail"
  else
    pass "$label ($n x '$good' in ${file##*/})"
  fi
}

echo "== CI toolchain ([ci], [skin]) =="
# Node runtime for the harness job and for the `rust` job's node --test suites.
all_stated "node -> ci.yml"      'node-version: *"[^"]*"' "node-version: \"$NODE_VERSION\"" 2 "$CI_WF"
# The Copilot CLI the issue-kind workflow installs runs on the same Node line.
all_stated "node -> issue-kind.yml" 'node-version: *"[^"]*"' "node-version: \"$NODE_VERSION\"" 1 "$ISSUE_KIND_WF"

# Python is the one value in this section that is NOT one value: two interpreter
# lines, for two disjoint dependency sets. So the binding is over the whole set —
# every `python-version:` in the workflow is one of the two the manifest
# declares, and each is used exactly as many times as declared. A third value
# appearing anywhere breaks the sum and reds, which is the property a per-value
# `want_in` cannot give.
py_total="$( { grep -oE 'python-version: *"[^"]*"' "$CI_WF" || true; } | wc -l | tr -d ' ')"
py_tools="$( { grep -oF "python-version: \"$PYTHON_TOOLS_VERSION\"" "$CI_WF" || true; } | wc -l | tr -d ' ')"
py_mecha="$( { grep -oF "python-version: \"$PYTHON_MECHA_VERSION\"" "$CI_WF" || true; } | wc -l | tr -d ' ')"
# 4 x tools: skin toolchain, the two tool-test jobs, engine-shelf (the cross-
# build shelf gate needs the same >= 3.11 tomllib floor build-release-binaries.sh
# does).
if [ "$py_tools" = "4" ] && [ "$py_mecha" = "1" ] && [ "$py_total" = "5" ]; then
  pass "python lines -> ci.yml (4 x $PYTHON_TOOLS_VERSION + 1 x $PYTHON_MECHA_VERSION = $py_total, none other)"
else
  fail "python lines -> ci.yml: $py_total selection(s), of which $py_tools at '$PYTHON_TOOLS_VERSION' and $py_mecha at '$PYTHON_MECHA_VERSION' — versions.toml declares 4 and 1 and nothing else"
fi

# engine-release.yml's shelf job reads the same manifest through the same
# stdlib tomllib floor, so it carries the same interpreter — one occurrence,
# and no other python-version line in this workflow (a second one would be an
# undeclared third selection, same defect class as the ci.yml check above).
py_total_rel="$( { grep -oE 'python-version: *"[^"]*"' "$ENGINE_RELEASE_WF" || true; } | wc -l | tr -d ' ')"
py_tools_rel="$( { grep -oF "python-version: \"$PYTHON_TOOLS_VERSION\"" "$ENGINE_RELEASE_WF" || true; } | wc -l | tr -d ' ')"
if [ "$py_tools_rel" = "1" ] && [ "$py_total_rel" = "1" ]; then
  pass "python lines -> engine-release.yml (1 x $PYTHON_TOOLS_VERSION, none other)"
else
  fail "python lines -> engine-release.yml: $py_total_rel selection(s), of which $py_tools_rel at '$PYTHON_TOOLS_VERSION' — versions.toml declares exactly 1"
fi

# The mecha cross-check's interpreter and its beet are ENTAILED, not chosen:
# mecha declares both floors itself. Recording them makes the reason machine-held
# instead of a sentence — lowering either line reds here rather than failing an
# install inside a required job, where the message would name pip and not the pin.
floor_report="$(python3 - "$PYTHON_MECHA_VERSION" "$MECHA_REQUIRES_PYTHON" "$BEET_VERSION" "$MECHA_REQUIRES_BEET" <<'FLOORS'
import sys
sys.stdout.reconfigure(newline="\n")  # CRLF-proof: tools/ci/check-python-shell-newlines.py


def parts(v):
    return tuple(int(x) for x in v.split(".") if x.isdigit())


got_py, floor_py, got_beet, floor_beet = sys.argv[1:5]
for label, got, floor in (
    ("mecha cross-check interpreter", got_py, floor_py),
    ("beet", got_beet, floor_beet),
):
    ok = parts(got) >= parts(floor)
    print(f"{'ok' if ok else 'FAIL'}\t{label} {got} vs mecha's declared floor {floor}")
FLOORS
)"
while IFS=$'\t' read -r status msg; do
  [ -n "$status" ] || continue
  if [ "$status" = "ok" ]; then pass "$msg"; else fail "$msg"; fi
done <<< "$floor_report"

# The packages CI installs into those interpreters, each an instrument of a
# required status check and so each named literally rather than resolved.
all_stated "mecha -> ci.yml"  'mecha==[0-9A-Za-z.*+!-]*'  "mecha==$MECHA_VERSION"   1 "$CI_WF"
all_stated "beet -> ci.yml"   'beet==[0-9A-Za-z.*+!-]*'   "beet==$BEET_VERSION"     1 "$CI_WF"
all_stated "pytest -> ci.yml" 'pytest==[0-9A-Za-z.*+!-]*' "pytest==$PYTEST_VERSION" 3 "$CI_WF"

# The Rust suite's instruments (spec-0126 §1). nextest and llvm-cov are installed
# by every job of the `rust` family through one composite action at the literal
# versions.toml records — twice each in that file: the cache key and the install
# line — and by nothing in ci.yml itself; the two scripts that run them outside
# CI, and the kill-set proof that runs cargo-mutants, hold no copy: each reads
# its key and refuses any other installed version. The coverage record names
# the instruments it was measured with, and they are these.
INSTRUMENTS_ACTION="$ROOT/.github/actions/suite-instruments/action.yml"
all_stated "cargo-nextest -> suite-instruments"  'cargo-nextest@[0-9A-Za-z.+-]*'  "cargo-nextest@$NEXTEST_VERSION"   2 "$INSTRUMENTS_ACTION"
all_stated "cargo-llvm-cov -> suite-instruments" 'cargo-llvm-cov@[0-9A-Za-z.+-]*' "cargo-llvm-cov@$LLVM_COV_VERSION" 2 "$INSTRUMENTS_ACTION"
all_stated "cargo-nextest -> ci.yml"  'cargo-nextest@[0-9A-Za-z.+-]*'  "cargo-nextest@$NEXTEST_VERSION"   0 "$CI_WF"
all_stated "cargo-llvm-cov -> ci.yml" 'cargo-llvm-cov@[0-9A-Za-z.+-]*' "cargo-llvm-cov@$LLVM_COV_VERSION" 0 "$CI_WF"
for pair in "tools/ci/test-coverage-map.sh:llvm_cov_version" "tools/ci/test-coverage-map.sh:nextest_version" "tools/ci/test-kill-set.sh:mutants_version"; do
  f="${pair%%:*}"; key="${pair##*:}"
  if grep -qF -- "$key" "$ROOT/$f"; then
    pass "$f reads [ci].$key from versions.toml"
  else
    fail "$f never reads [ci].$key — the instrument it runs is then pinned by nothing"
  fi
done
baseline_report="$(python3 - "$ROOT" "$NEXTEST_VERSION" "$LLVM_COV_VERSION" <<'PY'
import json, pathlib, sys, tomllib
sys.stdout.reconfigure(newline="\n")
root, nextest, llvm_cov = pathlib.Path(sys.argv[1]), sys.argv[2], sys.argv[3]
rec = root / ".github/coverage-baseline.json"
if not rec.is_file():
    print("ok\tno coverage record yet (.github/coverage-baseline.json)")
    raise SystemExit
inst = json.loads(rec.read_text(encoding="utf-8")).get("instrument", {})
rustc = tomllib.load((root / "rust-toolchain.toml").open("rb"))["toolchain"]["channel"]
for key, want in (("rustc", rustc), ("cargo_llvm_cov", llvm_cov), ("nextest", nextest)):
    got = inst.get(key)
    print(("ok" if got == want else "bad") + f"\tcoverage record instrument.{key} {got!r} (pin: {want!r})")
PY
)"
while IFS=$'\t' read -r status msg; do
  [ -n "$status" ] || continue
  if [ "$status" = "ok" ]; then pass "$msg"; else fail "$msg"; fi
done <<< "$baseline_report"

echo "== Skin toolchain ([skin], spec-0009) =="
# Four statements of one library version, and the fourth is the one that matters
# most: catalog.py stamps it into every emitted provenance record, so a bump that
# missed it would ship metadata naming a library that did not draw the picture.
all_stated "skinpy -> tools/creator/skin/requirements.txt" 'skinpy-extended==[0-9A-Za-z.*+!-]*' "skinpy-extended==$SKINPY_EXTENDED" 1 "$SKIN_REQ"
all_stated "skinpy -> tools/creator/skin/pyproject.toml"   'skinpy-extended==[0-9A-Za-z.*+!-]*' "skinpy-extended==$SKINPY_EXTENDED" 1 "$SKIN_PYPROJECT"
all_stated "skinpy -> tools/creator/skin/delve_skin/catalog.py" '"version": "[^"]*", "license"' "\"version\": \"$SKINPY_EXTENDED\", \"license\"" 1 "$SKIN_CATALOG"
# Its two runtime dependencies the committed bytes depend on, in both manifests.
all_stated "numpy -> tools/creator/skin/requirements.txt"  'numpy==[0-9A-Za-z.*+!-]*' "numpy==$SKIN_NUMPY" 1 "$SKIN_REQ"
all_stated "numpy -> tools/creator/skin/pyproject.toml"    'numpy==[0-9A-Za-z.*+!-]*' "numpy==$SKIN_NUMPY" 1 "$SKIN_PYPROJECT"
all_stated "pillow -> tools/creator/skin/requirements.txt" '[Pp]illow==[0-9A-Za-z.*+!-]*' "pillow==$SKIN_PILLOW" 1 "$SKIN_REQ"
all_stated "pillow -> tools/creator/skin/pyproject.toml"   '[Pp]illow==[0-9A-Za-z.*+!-]*' "pillow==$SKIN_PILLOW" 1 "$SKIN_PYPROJECT"

echo "== Server-jar bootstrap =="
# `server_jar_url` / `server_jar_sha256` stopped being provenance-only on 2026-08-05:
# validation/server-bootstrap-cache.sh performs the ONE live fetch of a `tier 2` run
# and verifies it against the pin. The way a consumer cannot drift from the manifest
# is to hold no COPY of the value, so what is asserted here is the absence of one:
# the script must read both keys out of versions.toml and must hardcode neither the
# checksum nor the download host. (This is NOT the 2026-07-30 jar cache returning —
# that was a read-only bind mount of the jar, which itzg's rename-into-place could
# not target; this is a copy, and its point is the fetch COUNT, not speed.)
if [ -f "$BOOTSTRAP_SH" ]; then
  if grep -q 'server_jar_url' "$BOOTSTRAP_SH" && grep -q 'server_jar_sha256' "$BOOTSTRAP_SH"; then
    pass "bootstrap script reads server_jar_url + server_jar_sha256 from versions.toml"
  else
    fail "validation/server-bootstrap-cache.sh must read server_jar_url and server_jar_sha256 from versions.toml"
  fi
  # `grep -c` counts the whole file; it never stops reading early.
  strayhash="$(grep -cE '[0-9a-f]{64}' "$BOOTSTRAP_SH" || true)"
  strayurl="$(grep -cF 'piston-data.mojang.com' "$BOOTSTRAP_SH" || true)"
  if [ "$strayhash" -eq 0 ] && [ "$strayurl" -eq 0 ]; then
    pass "bootstrap script hardcodes no checksum and no download host"
  else
    fail "validation/server-bootstrap-cache.sh hardcodes a checksum ($strayhash line(s)) or the Mojang host ($strayurl line(s)) — read them from versions.toml, or the pin and the fetch can disagree"
  fi
else
  fail "validation/server-bootstrap-cache.sh missing — it is the single-fetch bootstrap tier 2 depends on"
fi

# ---------------------------------------------------------------------------
# The plugin's two format validators (versions.toml [ci], spec-0063 §8).
#
# They are the one pair whose consumer must NOT carry the literal: ci.yml reads
# both numbers out of versions.toml at run time, so what is asserted here is the
# INDIRECTION — that the workflow reads each key — and, in the same breath, that
# no second copy of either number stands anywhere in it. A binder that only
# looked for the literal would pass a workflow that had stopped reading the
# manifest and pinned its own.
echo "== Plugin format validators =="
for key in skills_ref_version claude_code_version; do
  if grep -qF -- "$key" "$CI_WF"; then
    pass "ci.yml reads [ci].$key from versions.toml"
  else
    fail "ci.yml never reads [ci].$key — the validator it pins is then pinned by nothing"
  fi
done
no_conflict "skills-ref version (no second copy)" 'skills-ref@[0-9][0-9.]*' \
  "skills-ref@$SKILLS_REF_VERSION" "$CI_WF"
no_conflict "claude-code version (no second copy)" '@anthropic-ai/claude-code@[0-9][0-9.]*' \
  "@anthropic-ai/claude-code@$CLAUDE_CODE_VERSION" "$CI_WF"

echo
if [ "$fails" -ne 0 ]; then
  echo "check-versions: $fails inconsistency(ies) vs versions.toml"; exit 1
fi
echo "check-versions: all consumers agree with versions.toml"
