#!/usr/bin/env bash
# The repo's ONE reading of "the pinned server refused a resource it was handed",
# for every tool that boots a server over a built datapack and holds its log.
#
#   . "$REPO_ROOT/tools/lib/load-check.sh"
#   dw_load_refusals "$log_file"                         # one `<what>|<id>` per refusal
#   dw_load_bound "$build_dir" "$log_file" [<pack>...]   # the binding line; non-zero when vacuous
#   dw_load_check "$build_dir" "$log_file" [<pack>...]   # both, judged: non-zero on a refusal or a zero binding
#
# `<pack>...` are the datapacks of the build the run mounted, as paths under
# the build tree; absent, the three the PackTest suite mounts (`DW_LOAD_PACKS`).
# A trial (`validation/packtest-run.sh --trial <name>`) mounts `datapack` and
# `trials/<name>` and names both.
#
# ## Why the log is read
#
# The static layer proves a resource is well-formed JSON and names things that
# exist; it does not prove the pinned game accepts the resource's structure
# (spec-0144 §3, §8). The game says so at load, in its own words, and a run
# nobody reads cannot fail: PackTest turns some of those lines into a failed
# test count, which names nothing and conflates with a failed test, and a
# registry that does not load ends the server with no count at all.
#
# ## The lines (measured on the pinned 1.21.11 server, `docs/reference/authored-content.md`)
#
#   Failed to load <what> <id> - <reason>         a resource the loader dropped
#   INFO]:    - <what> <id>                       PackTest's recap of the same, after the suite
#   >> Errors in element <id>:                    a registry element that did not parse (fatal)
#   Unbound values in registry ...: [<ids>]       a tag of a registry names a value it lacks (fatal)
#   Failed to load vanilla datapack               the pack set did not load (fatal)
#
# `<what>` is the server's own noun (`function`, `advancement`, `predicate`,
# `loot table`, `tag`, `tags/function`, ...). The id is `<namespace>:<path>`.
# Each line carries ANSI colour, which is stripped before reading.
#
# ## The binding
#
# A gate that binds to nothing is vacuous, so `dw_load_bound` states what the
# check stood on: the number of shipped resources it enumerated from the tree,
# by kind, over every datapack the run mounted, and the server's own count of
# advancements it loaded, and, for the tests a packtest datapack ships, the
# server's own count of tests it loaded beside the files the tree holds (two
# observers of one population, which must agree). It is non-zero (and `dw_load_check` with it) when the
# tree ships no resource, when a kind directory the tree ships holds no resource
# file, or when the log never reached the point where the server reports what it
# loaded: a log that stopped before then proves nothing about the resources.

# The datapacks the PackTest suite mounts (`validation/compose.yaml`, service
# `packtest`): what the check reads when the caller names none.
DW_LOAD_PACKS="datapack packtest-datapack creator-datapack"

# The ANSI escape the server paints a refusal with.
DW_LOAD_ESC=$'\033'

# dw_load_clean <log-file> — the log, escape codes removed.
dw_load_clean() {
  sed -e "s/${DW_LOAD_ESC}\\[[0-9;]*m//g" "$1"
}

# dw_load_refusals <log-file> — every refusal in the log, as `<what>|<id>`, sorted,
# each once. Prints nothing for a clean log. The status is 0 either way: whether a
# refusal is one is `dw_load_check`'s judgement, and a missing file is an error.
dw_load_refusals() {
  local log="${1:?dw_load_refusals <log-file>}"
  [ -f "$log" ] || { echo "load-check: no log at $log" >&2; return 2; }
  local id='[a-z0-9_.-]+:[a-z0-9_./-]+'
  dw_load_clean "$log" | sed -n -E \
    -e "s#^.*Failed to load ([a-z/ ]+) (${id}) - .*\$#\\1|\\2#p" \
    -e "s#^.*INFO\\]: +- ([a-z/ ]+) (${id})\$#\\1|\\2#p" \
    -e "s#^.*>> Errors in element (${id}):.*\$#registry element|\\1#p" \
    -e "s#^.*Failed to load vanilla datapack.*\$#datapack|vanilla pack set#p" \
    -e "s#^.*Unbound values in registry .*\\]: \\[(.*)\\].*\$#registry values|\\1#p" |
    awk -F'|' '$1 == "registry values" { n = split($2, v, ", "); for (i = 1; i <= n; i++) print "registry value|" v[i]; next } { print }' | LC_ALL=C sort -u
}

# dw_load_kinds <build-dir> [<pack>...] — `<kind> <count>` for every resource
# kind the tree ships, over the mounted datapacks (`DW_LOAD_PACKS` when none is
# named), in sorted order. A kind is the directory
# under `data/<namespace>/` (`tags/<registry>` for a tag, `worldgen/...` joined
# to `worldgen`); the count is the files under it. A kind directory holding no
# file counts 0, which is how an empty one is seen.
dw_load_kinds() {
  local build="${1:?dw_load_kinds <build-dir> [<pack>...]}" pack ns kdir kind packs
  shift
  packs="${*:-$DW_LOAD_PACKS}"
  for pack in $packs; do
    [ -d "$build/$pack/data" ] || continue
    for ns in "$build/$pack/data"/*/; do
      [ -d "$ns" ] || continue
      for kdir in "$ns"*/; do
        [ -d "$kdir" ] || continue
        kind="$(basename "$kdir")"
        if [ "$kind" = tags ]; then
          for sub in "$kdir"*/; do
            [ -d "$sub" ] || continue
            printf 'tags/%s %s\n' "$(basename "$sub")" "$(find "$sub" -type f | wc -l | tr -d ' ')"
          done
        else
          printf '%s %s\n' "$kind" "$(find "$kdir" -type f | wc -l | tr -d ' ')"
        fi
      done
    done
  done | LC_ALL=C sort | awk '{ n[$1] += $2 } END { for (k in n) print k, n[k] }' | LC_ALL=C sort
}

# dw_load_bound <build-dir> <log-file> [<pack>...] — the binding line on
# stdout. Returns 1, with the reason on stderr, when the check stood on nothing.
dw_load_bound() {
  local build="${1:?dw_load_bound <build-dir> <log-file> [<pack>...]}" log="${2:?}" packs kinds total=0 nkinds=0 empty="" k n line loaded tests_shipped=0 tests_loaded
  shift 2
  packs="${*:-$DW_LOAD_PACKS}"
  kinds="$(dw_load_kinds "$build" "$@")"
  while read -r k n; do
    [ -n "$k" ] || continue
    nkinds=$((nkinds + 1))
    total=$((total + n))
    line="${line:-}${line:+, }$k $n"
    [ "$n" -gt 0 ] || empty="$empty $k"
    [ "$k" != test ] || tests_shipped="$n"
  done <<EOF
$kinds
EOF
  loaded="$(dw_load_clean "$log" | sed -n -E 's/^.*Loaded ([0-9]+) advancements.*$/\1/p' | tail -n 1)"
  tests_loaded="$(dw_load_clean "$log" | sed -n -E 's/^.*Loaded ([0-9]+) tests.*$/\1/p' | tail -n 1)"
  printf 'load check: bound to %s shipped resource(s) of %s kind(s) in %s (%s); the server reported %s advancement(s) loaded and %s of the %s shipped test(s)\n' \
    "$total" "$nkinds" "$packs" "${line:-none}" "${loaded:-none}" "${tests_loaded:-none}" "$tests_shipped"
  if [ "$total" -eq 0 ]; then
    echo "load-check: the tree under $build ships no resource, so a clean log says nothing about it" >&2
    return 1
  fi
  if [ -n "$empty" ]; then
    echo "load-check: a kind the tree ships holds no resource file:$empty" >&2
    return 1
  fi
  if [ -z "$loaded" ]; then
    echo "load-check: the log never reports 'Loaded N advancements', so the server did not get as far as loading the datapacks and an empty refusal list means nothing" >&2
    return 1
  fi
  if [ "$tests_shipped" -gt 0 ] && [ "${tests_loaded:-none}" != "$tests_shipped" ]; then
    echo "load-check: the tree ships $tests_shipped test file(s) and the server reports loading ${tests_loaded:-none}: a test the server did not load never ran" >&2
    return 1
  fi
  return 0
}

# dw_load_check <build-dir> <log-file> [<pack>...] — the judgement. Prints the
# binding line, then every refusal as `load check: REFUSED <what> <id>`; returns
# 0 only when the binding holds and there is none.
dw_load_check() {
  local build="${1:?dw_load_check <build-dir> <log-file> [<pack>...]}" log="${2:?}" refusals bound=0 n=0 what id
  shift 2
  dw_load_bound "$build" "$log" "$@" || bound=1
  refusals="$(dw_load_refusals "$log")" || return 2
  while IFS='|' read -r what id; do
    [ -n "$what" ] || continue
    n=$((n + 1))
    printf 'load check: REFUSED %s %s\n' "$what" "$id" >&2
  done <<EOF
$refusals
EOF
  if [ "$n" -gt 0 ]; then
    printf 'load check: the pinned server refused %s resource(s) of what the tree ships\n' "$n" >&2
    return 1
  fi
  return "$bound"
}
