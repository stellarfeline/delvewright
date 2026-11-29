#!/usr/bin/env bash
# The load check's own perturbation test (spec-0144 §8): the pinned server is
# handed one broken resource of each kind a campaign's content may hold, and the
# PackTest ladder must go red and name the resource.
#
#   EULA=TRUE validation/load-check-plants.sh --project <id-prefix> --output <build-tree>
#
# A plant is a directory of `validation/load-check-plants/`: `data/dwplant/...`
# holds the one broken resource, each file under a `.plant` suffix that is taken
# off as it is laid (a broken JSON document cannot sit in the tree as `.json`: the
# repository's canonical-form sweep reads every one), and `EXPECT` holds `batch` or `alone` on its
# first line and, on each line after it, a `<what>|<id>` the shared rule
# (`tools/lib/load-check.sh`) must read out of the server's log. `alone` is a
# plant that ends the server (a registry that does not load), so it boots by
# itself; the rest boot together.
#
# What the run does, each boot through `validation/packtest-run.sh`, the ladder:
#   1. CONTROL: the build, trimmed to one test, with no plant. It must pass and
#      print the load check's binding line. A control that is red would make every
#      plant's red a statement about the control.
#   2. one boot of every `batch` plant, and one boot per `alone` plant. Each must
#      end red, and its output must carry `load check: REFUSED <what> <id>` for
#      every line its `EXPECT` names.
#
# The build is trimmed to one test (`<kind>/test`, the first by path) so a boot
# costs the server's start, not the suite: the plants judge the load check, not
# the campaign. Exit: the number of plants not named, or of boots that did not
# end as expected; 2 for a usage error.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"

usage() {
  echo "usage: EULA=TRUE validation/load-check-plants.sh --project <id-prefix> --output <build-tree>" >&2
  exit 2
}

project=""
output=""
while [ $# -gt 0 ]; do
  case "$1" in
    --project|-p) [ $# -ge 2 ] || usage; project="$2"; shift 2 ;;
    --output|-o)  [ $# -ge 2 ] || usage; output="$2";  shift 2 ;;
    *) usage ;;
  esac
done
[ -n "$project" ] && [ -n "$output" ] || usage
: "${EULA:?set EULA=TRUE to accept the Mojang EULA (https://aka.ms/MinecraftEULA)}"
case "$output" in /*) ;; *) output="$(cd "$output" && pwd)" ;; esac
[ -d "$output/packtest-datapack" ] || { echo "load-check-plants: no build tree at $output" >&2; exit 2; }

plants="$here/load-check-plants"
work="$(mktemp -d "${TMPDIR:-/tmp}/dw-load-check-plants.XXXXXX")"
trap 'rm -rf "$work"' EXIT

# The base: the four directories the packtest service mounts, one test kept.
base="$work/base"
mkdir -p "$base"
for d in datapack packtest-datapack creator-datapack server; do
  [ -d "$output/$d" ] && cp -R "$output/$d" "$base/$d"
done
first_test="$(find "$base/packtest-datapack/data" -path '*/test/*' -type f | LC_ALL=C sort | sed -n '1p')"
[ -n "$first_test" ] || { echo "load-check-plants: the build ships no test to keep" >&2; exit 2; }
find "$base/packtest-datapack/data" -path '*/test/*' -type f ! -path "$first_test" -delete

# lay <plant-dir> <datapack-dir> — the plant's resource into <datapack-dir>/data/dwplant,
# its `.plant` suffix taken off.
lay() {
  local f dest
  while IFS= read -r f; do
    dest="$2/data/dwplant/${f#"$1"/data/dwplant/}"
    mkdir -p "$(dirname "$dest")"
    cp "$f" "${dest%.plant}"
  done < <(find "$1/data/dwplant" -type f | LC_ALL=C sort)
}

misses=0
boots=0
named=0
wanted=0

# boot <label> <tree> <expect-red: 1|0> <expected-tuples-file>
boot() {
  local label="$1" tree="$2" red="$3" expect="$4" out rc what_id line
  out="$work/$label.out"
  boots=$((boots + 1))
  echo "==> load-check-plants: boot '$label'"
  set +e
  "$here/packtest-run.sh" --project "$project-$label" --output "$tree" >"$out" 2>&1
  rc=$?
  set -e
  if [ "$red" -eq 0 ]; then
    if [ "$rc" -ne 0 ] || ! grep -q '^load check: bound to ' "$out"; then
      echo "::error::load-check-plants: the control '$label' did not pass with a binding line (exit $rc)" >&2
      tail -n 20 "$out" >&2
      misses=$((misses + 1))
    else
      grep '^load check: bound to ' "$out"
    fi
    return
  fi
  if [ "$rc" -eq 0 ]; then
    echo "::error::load-check-plants: '$label' ended GREEN with a broken resource shipped" >&2
    misses=$((misses + 1))
  fi
  while IFS= read -r what_id; do
    [ -n "$what_id" ] || continue
    wanted=$((wanted + 1))
    line="load check: REFUSED ${what_id%%|*} ${what_id#*|}"
    if grep -qF -- "$line" "$out"; then
      named=$((named + 1))
      echo "named: $line"
    else
      echo "::error::load-check-plants: '$label' did not name \`$line\`" >&2
      misses=$((misses + 1))
    fi
  done <"$expect"
}

: >"$work/none"
boot control "$base" 0 "$work/none"

batch="$work/batch"
cp -R "$base" "$batch"
: >"$work/batch.expect"
count=0
for p in "$plants"/*/; do
  p="${p%/}"
  [ -f "$p/EXPECT" ] || { echo "::error::load-check-plants: $p has no EXPECT" >&2; exit 2; }
  count=$((count + 1))
  mode="$(sed -n '1p' "$p/EXPECT")"
  case "$mode" in
    batch)
      lay "$p" "$batch/datapack"
      sed -n '2,$p' "$p/EXPECT" >>"$work/batch.expect"
      ;;
    alone)
      tree="$work/alone-$(basename "$p")"
      cp -R "$base" "$tree"
      lay "$p" "$tree/datapack"
      sed -n '2,$p' "$p/EXPECT" >"$work/$(basename "$p").expect"
      boot "$(basename "$p")" "$tree" 1 "$work/$(basename "$p").expect"
      rm -rf "$tree"
      ;;
    *) echo "::error::load-check-plants: $p/EXPECT line 1 is '$mode', not batch or alone" >&2; exit 2 ;;
  esac
done
[ "$count" -gt 0 ] || { echo "::error::load-check-plants: no plant under $plants" >&2; exit 2; }
boot batch "$batch" 1 "$work/batch.expect"

echo "==> load-check-plants: $count plant(s) in $boots boot(s) (control included); $named of $wanted expected refusal(s) named; $misses miss(es)"
[ "$wanted" -gt 0 ] || { echo "::error::load-check-plants: no refusal was expected, so nothing was judged" >&2; exit 1; }
exit "$misses"
