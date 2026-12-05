#!/usr/bin/env bash
#
# Build the cross-OS determinism subject and digest it.
#
# ## Why this is a script and not two workflow blocks
#
# The comparison this feeds is only meaningful if both hosts built THE SAME
# THING. Two `run:` blocks, one per operating system, are two statements of one
# subject: they can drift by a flag, and the day they do the comparison stops
# being about determinism and starts being about the workflow file, with nothing
# to say so. One script, invoked identically on both runners, removes that
# question — and it is what a creator runs on their own machine, which is the
# floor this project holds above every convenience.
#
# ## Why the metrics gym
#
# `delvec metrics --gym` generates a whole site-plan campaign FROM the compiler's
# own metrics table (spec-0049 §2.3). Three properties make it the right subject:
#
#   * it needs no prefab library, so neither runner checks out the content repo,
#     fetches git-lfs, or depends on the content pin;
#   * it is GENERATED rather than committed, so the subject cannot go stale
#     against the engine — the moment the table moves, so does the campaign;
#   * the table carries derived floating-point values, and float formatting is
#     precisely where a libm difference between platforms would surface. A
#     committed fixture would have compared two copies of the same bytes and
#     proved nothing about the arithmetic.
#
# Both the generated campaign and the built output tree are digested, so a
# divergence in the generator and a divergence in emission are each visible, and
# the report says which file moved.
#
# ## The second subject: the gallery primary
#
# `--subject gallery` digests the engine's own campaign (spec-0039): the prefab
# directory `tools/ci/gallery-prefabs.py` generates (the generator and `delvec
# detail`/`sculpt`), the primary as `tools/ci/gallery_domain.py` materialises
# it, and its `--lang en` build. It is the subject that exercises every surface
# the DSL declares, so it is the cross-OS probe of the gallery build that a
# committed baseline used to be (ADR-0034). The prefab directory is generated
# here on both hosts rather than handed in, so the invocation is identical and
# the generator's own cross-OS bytes are compared too.
#
# ## Usage
#
#   tools/ci/determinism-subject.sh --delvec target/debug/delvec --out digest.txt
#                                [--subject gym|gallery] [--work DIR]

set -euo pipefail

DELVEC=""
OUT=""
WORK=""
SUBJECT="gym"

while [ $# -gt 0 ]; do
  case "$1" in
    --delvec) DELVEC="$2"; shift 2;;
    --out)    OUT="$2"; shift 2;;
    --work)   WORK="$2"; shift 2;;
    --subject) SUBJECT="$2"; shift 2;;
    -h|--help)
      sed -n '2,52p' "$0"; exit 0;;
    *)
      echo "determinism-subject: unknown argument \`$1\`" >&2; exit 2;;
  esac
done

if [ -z "$DELVEC" ] || [ -z "$OUT" ]; then
  echo "determinism-subject: --delvec BIN and --out FILE are both required" >&2
  exit 2
fi
case "$SUBJECT" in
  gym|gallery) ;;
  *) echo "determinism-subject: --subject is \`gym\` or \`gallery\`, not \`$SUBJECT\`" >&2; exit 2;;
esac
if [ ! -x "$DELVEC" ]; then
  echo "determinism-subject: \`$DELVEC\` is not an executable file. Build one:" >&2
  echo "    cargo build --locked -p delvec --bin delvec" >&2
  exit 1
fi

here="$(cd "$(dirname "$0")/../.." && pwd)"

if [ -z "$WORK" ]; then
  WORK="$here/determinism-subject-work"
fi
rm -rf "$WORK"
mkdir -p "$WORK/campaign" "$WORK/prefabs"

echo "determinism-subject: engine   — $("$DELVEC" --version)"
echo "determinism-subject: subject  — $SUBJECT"
echo "determinism-subject: cwd      — $(pwd)"
echo "determinism-subject: work dir — $WORK"

# Run one delvec verb, say what is being run BEFORE running it, and on a
# non-zero exit print what the engine itself said.
#
# The first version of this script sent both verbs' output to a log file and let
# `set -e` end the run. The macOS runner then failed with a bare
# `Process completed with exit code 10` and NOTHING else — the engine's own
# diagnostic, which named the missing path in one line, was sitting in a file
# nobody read. A command whose response nobody reads cannot fail informatively.
run_verb() {
  label="$1"; shift
  echo "determinism-subject: $label — $DELVEC $*"
  set +e
  "$DELVEC" "$@" > "$WORK/$label.log" 2>&1
  status=$?
  set -e
  if [ "$status" -ne 0 ]; then
    echo "determinism-subject: \`$label\` exited $status. What the engine said:" >&2
    sed 's/^/    /' "$WORK/$label.log" >&2
    exit "$status"
  fi
}

# Run one python tool of this tree, saying what is run first and printing what
# it said on a non-zero exit, as `run_verb` does for the engine.
run_tool() {
  label="$1"; shift
  echo "determinism-subject: $label — python3 $*"
  set +e
  python3 "$@" > "$WORK/$label.log" 2>&1
  status=$?
  set -e
  if [ "$status" -ne 0 ]; then
    echo "determinism-subject: \`$label\` exited $status. What it said:" >&2
    sed 's/^/    /' "$WORK/$label.log" >&2
    exit "$status"
  fi
}

# **What a build keeps beside its campaign is not the subject.** `delvec build`
# writes `<campaign>/.out/` (spec-0151 §10.9): the store of proofs, the proof
# ledger and the reach bank, each named for and keyed by the SHA-256 of the
# running executable's own bytes. Two hosts run two executables, so the cache
# differs by construction, and the spec states that nothing of it enters the
# build tree. It is moved out of the digested root here, every `.out/` the
# engine left under it, each one named with its file count, so what is set
# aside is printed rather than silently skipped; the build tree itself is
# digested whole.
set_aside_caches() {
  root="$1"
  mkdir -p "$WORK/caches"
  found=0
  while IFS= read -r -d '' dir; do
    rel="${dir#"$root"/}"
    files="$(find "$dir" -type f | wc -l | tr -d ' ')"
    echo "determinism-subject: set aside — $rel ($files file(s)), the engine's cache of its own work (spec-0151 §10.9), not output"
    mkdir -p "$WORK/caches/$(dirname "$rel")"
    mv "$dir" "$WORK/caches/$rel"
    found=$((found + 1))
  done < <(find "$root" -type d -name .out -prune -print0 | sort -z)
  echo "determinism-subject: set aside $found cache director(y/ies) under the subject"
}

if [ "$SUBJECT" = "gallery" ]; then
  # The pieces, the materialised primary and its build. The prefab directory,
  # the campaign and the output tree are all digested; the logs are not.
  mkdir -p "$WORK/subject"
  run_tool prefabs "$here/tools/ci/gallery-prefabs.py" --delvec "$DELVEC" --out "$WORK/subject/prefabs"
  run_tool materialise "$here/tools/ci/gallery_domain.py" materialise "$WORK/subject/campaign"
  run_verb build --lang en build "$WORK/subject/campaign" -o "$WORK/subject/out" \
    --prefabs "$WORK/subject/prefabs"
  set_aside_caches "$WORK/subject"
  python3 "$here/tools/ci/tree-digest.py" --root "$WORK/subject" --out "$OUT"
  exit 0
fi

# The campaign, generated from the compiler's own metrics table.
run_verb metrics metrics --gym "$WORK/campaign"

# The build, with an EMPTY prefab library of its own.
#
# `--prefabs` defaults to `campaigns/prefabs`, and `delvec build` READS that
# directory whatever the campaign turns out to place — so a site-plan campaign,
# which places nothing from a library, still refuses at exit 10 (`internal
# error: cannot read prefabs dir campaigns/prefabs`) when the directory is not
# there. This script's claim is that the subject is self-contained; that claim
# was true of what the gym PLACES and false of what the compiler READS, and it
# went unnoticed because both places it had been run carried the directory —
# a dev worktree through the `campaigns/` symlink, and the `rust` job through
# `./.github/actions/checkout-content`. The macOS runner has neither, which is
# the one host where the claim was ever actually tested.
#
# An empty directory rather than the content library, deliberately: it makes the
# independence STRUCTURAL instead of incidental. The subject cannot come to
# depend on a prefab, the content pin cannot move its bytes, and no runner needs
# git-lfs. Measured: the digest with an empty library is byte-identical to the
# digest with the real one.
run_verb build build "$WORK/campaign" -o "$WORK/out" --prefabs "$WORK/prefabs"

# `metrics.log`, `build.log` and the empty prefab directory are deliberately
# OUTSIDE the digested root: they carry the tool's own diagnostics and its
# inputs, not the artifact, and the artifact is what ADR-0006 promises about.
mkdir -p "$WORK/subject"
mv "$WORK/campaign" "$WORK/subject/campaign"
mv "$WORK/out" "$WORK/subject/out"
set_aside_caches "$WORK/subject"

python3 "$here/tools/ci/tree-digest.py" --root "$WORK/subject" --out "$OUT"
