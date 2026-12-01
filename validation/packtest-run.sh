#!/usr/bin/env bash
# PackTest ladder entry (spec-0003 PackTest tier). One build tree, one compose
# project, one exit code = the number of failed tests.
#
#   EULA=TRUE validation/packtest-run.sh --project dw-<id> [--output ./delve-output]
#   EULA=TRUE validation/packtest-run.sh --project dw-<id> --output <tree> --trial <name>
#
# ## A play's trial
#
# `--trial <name>` runs ONE trial pack of the build (`<tree>/trials/<name>/`,
# spec-0149) instead of the PackTest suite: the compose `trial` service mounts
# the shipped `datapack/` and that pack and nothing else, so its test is alone
# on a fresh server of its own. Everything below applies to it unchanged — the
# required project, the seeded bootstrap, the heap binding, the watch — with
# the budget asked of the trial pack's tests and the load check of the two
# packs mounted.
#
# ## Why the project id is REQUIRED
#
# The compose project is now the ONLY name a ladder has: `compose.yaml` pins no
# container name and publishes no port, so `-p <id>` isolates the whole stack.
# That is what lets two ladders run side by side on one host instead of queueing
# on a mutex. It only holds if every caller actually passes a distinct id — so an
# invocation without one FAILS here rather than silently landing in compose's
# default project (`validation`), which is a shared name by another route and
# exactly the collision this replaced.
#
# `--output` is the build tree to boot (default `./delve-output`, relative to
# `validation/`). The generated suite is per-campaign — a template class is only
# proven live by a campaign that emits it — so CI runs this script once per
# fixture, each with its own project and tree.
#
# Teardown is `fresh-volumes.sh --project <id>`: it removes only this project and
# PROVES it. Never a bare `docker compose down`, never `docker rm` of a container
# this script did not create.
#
# ## Why it seeds the world volume before booting
#
# The Mojang server jar is never baked into an image (ADR-0010, EULA), so a server
# on a FRESH volume bootstraps it live. Isolation gives every ladder its own fresh
# volume — which is right — but it also meant every ladder ran its own live
# bootstrap, and `tier 2` runs six of them. One Mojang blip in any one reddened a
# required status check with nothing to do with the datapack under test.
#
# So the bootstrap is fetched and sha256-verified ONCE (`server-bootstrap-cache.sh`,
# idempotent — a warm cache costs nothing) and COPIED into this project's world
# volume before the server starts. Measured: with the seed in place the whole
# PackTest suite runs green under `--network none`. Isolation is unchanged: the copy
# lands in THIS project's volume and `fresh-volumes.sh` still removes it.
#
# ## Why the run is watched, and bounded
#
# A server that runs out of Java heap loading structure templates does not exit:
# it logs `java.lang.OutOfMemoryError`, starts the suite over a world missing
# its templates, and goes quiet — a ladder once waited ~20 minutes on one with
# no log growth. So the run is watched (`dw_server_watch`, the shared rule in
# `tools/lib/server-heap.sh`): the OOM line ends it at once, exit 125, named;
# and a run still going past its budget ends as a timeout, exit 124. The
# budget is the build's own (`dw_packtest_budget`, `tools/lib/packtest-budget.sh`):
# the sum of the timeouts its tests declare plus a start-up allowance, printed
# with its parts, so a long suite is never stopped while it is still making
# progress and a hang is still stopped.
# Neither is a test count. The heap the server got is asserted from its own log
# (`max to <versions.toml [server].heap_max>`), so a default that never reached
# the JVM reds rather than passing on itzg's 1G.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"

usage() {
  cat >&2 <<'USAGE'
usage: EULA=TRUE validation/packtest-run.sh --project <compose-project>
                                            [--output <build-tree>]
                                            [--timeout <seconds>]
                                            [--trial <name>]

  --project  REQUIRED. The compose project this ladder owns (e.g. dw-worker-7).
             Distinct per concurrent ladder; there is no default, because a
             shared default is what made ladders queue on each other.
  --output   Build tree to boot, relative to validation/ (default ./delve-output).
  --timeout  An explicit override, printed as one, of the seconds the server
             run may take before it is stopped and reported as a timeout,
             exit 124. Absent, the budget is the build's: the timeouts its
             tests declare plus a start-up allowance (tools/lib/packtest-budget.sh).
  --trial    Run the trial pack <build-tree>/trials/<name>/ alone over the
             shipped datapack, in place of the PackTest suite (spec-0149). The
             name is a directory under trials/: lowercase letters, digits, '_',
             '-' and '.'; a name the tree does not hold is refused (exit 2).

  Exit: the number of failed tests; 125 when the server ran out of heap
  (java.lang.OutOfMemoryError); 124 when the run passed --timeout; 1 when a
  binding below did not hold.
USAGE
  exit 2
}

project=""
output="${DELVE_OUTPUT:-./delve-output}"
timeout=""
trial=""
while [ $# -gt 0 ]; do
  case "$1" in
    --project|-p) [ $# -ge 2 ] || usage; project="$2"; shift 2 ;;
    --output|-o)  [ $# -ge 2 ] || usage; output="$2";  shift 2 ;;
    --timeout)    [ $# -ge 2 ] || usage; timeout="$2"; shift 2 ;;
    --trial)      [ $# -ge 2 ] || usage; trial="$2";   shift 2 ;;
    -h|--help) usage ;;
    *) echo "packtest-run: unknown argument '$1'" >&2; usage ;;
  esac
done

if [ -z "$project" ]; then
  echo "packtest-run: --project <compose-project> is REQUIRED — two ladders sharing" >&2
  echo "  compose's default project would collide on volumes and tear each other down." >&2
  usage
fi
: "${EULA:?set EULA=TRUE to accept the Mojang EULA (https://aka.ms/MinecraftEULA)}"
case "$timeout" in
  '') ;;
  *[!0-9]*) echo "packtest-run: --timeout '$timeout' is not a whole number of seconds" >&2; usage ;;
esac
case "$trial" in
  '') ;;
  .*|*[!a-z0-9_.-]*) echo "packtest-run: --trial '$trial' is not the name of a directory under trials/" >&2; usage ;;
esac

# The heap default and the OOM rule every server this engine starts shares.
# shellcheck source=tools/lib/server-heap.sh
. "$here/../tools/lib/server-heap.sh"
# The one reading of what the pinned server refused at load (spec-0144 §8).
# shellcheck source=tools/lib/load-check.sh
. "$here/../tools/lib/load-check.sh"
# The tree compose boots is `$output` resolved against THIS directory (the
# compose file's); the heap statement is read from that same tree.
build_dir="$(dw_compose_build_dir "$here" "$output")" || exit 2
heap_max="$(dw_server_heap_max "$build_dir")"
# What the run mounts: the PackTest suite (the `packtest` service), or one
# trial pack alone over the shipped datapack (the `trial` service). `load_packs`
# empty is the load check's own default, the three packs the suite mounts.
if [ -n "$trial" ]; then
  if [ ! -d "$build_dir/trials/$trial/data" ] || [ ! -f "$build_dir/trials/$trial/pack.mcmeta" ]; then
    echo "packtest-run: the build tree at $build_dir holds no trial pack trials/$trial (no pack.mcmeta and data/)" >&2
    exit 2
  fi
  service=trial
  load_packs="datapack trials/$trial"
  export DW_TRIAL="$trial"
else
  service=packtest
  load_packs=""
fi
# The run's budget, from what the build declares (one rule, sourced).
# shellcheck source=tools/lib/packtest-budget.sh
. "$here/../tools/lib/packtest-budget.sh"
if [ -n "$trial" ]; then
  budget="$(dw_packtest_budget "$build_dir" "trials/$trial")" || exit 2
else
  budget="$(dw_packtest_budget "$build_dir")" || exit 2
fi
read -r budget_s budget_tests budget_ticks <<<"$budget"
if [ -z "$timeout" ]; then
  timeout="$budget_s"
  bound="bounded at ${timeout}s, the build's budget: ${DW_PACKTEST_START_SECONDS}s start-up + ${budget_ticks} tick(s) the ${budget_tests} test(s) declare at ${DW_GAME_TICKS_PER_SECOND}/s"
else
  bound="bounded at ${timeout}s by an explicit --timeout OVERRIDE of the build's budget ${budget_s}s (${budget_tests} test(s), ${budget_ticks} tick(s))"
fi

export DELVE_OUTPUT="$output"
cache="${DW_SERVER_CACHE:-$here/server-cache}"
export DW_SERVER_CACHE="$cache"
if [ -n "$trial" ]; then
  COMPOSE=(docker compose -p "$project" -f "$here/compose.yaml" --profile trial)
else
  COMPOSE=(docker compose -p "$project" -f "$here/compose.yaml" --profile packtest)
fi

cleanup() { "$here/fresh-volumes.sh" --project "$project" >/dev/null 2>&1 || true; }
trap cleanup EXIT

if [ -n "$trial" ]; then
  echo "==> packtest: project '$project', build tree '$output', trial pack 'trials/$trial' alone over 'datapack'"
else
  echo "==> packtest: project '$project', build tree '$output'"
fi

# The one live bootstrap fetch, shared by every ladder in this job. Idempotent: a
# warm cache performs no fetch at all. If Mojang really is unreachable this exits
# here, before a server boots and before a datapack is evaluated, with an error
# naming the network — never mistakable for a PackTest failure.
"$here/server-bootstrap-cache.sh" --cache "$cache"

"$here/fresh-volumes.sh" --project "$project"

# Copy the bootstrap overlay into THIS project's world volume. `compose run` is what
# creates the volume, so it is compose-labelled exactly like the one `up` would make
# and `fresh-volumes.sh` still tears it down. The image's own /data (the pre-baked
# Fabric launcher) is populated into the empty volume first, then the overlay lands
# on top; the copy is writable, so itzg's and Fabric's rename-into-place paths stay
# available.
echo "==> packtest: seeding the server bootstrap into '$project' world volume"
"${COMPOSE[@]}" run --rm --no-deps --entrypoint /bin/bash "$service" -c '
  set -euo pipefail
  n="$(find /seed -type f | wc -l | tr -d " ")"
  if [ "$n" -eq 0 ]; then
    echo "::error::the server-bootstrap cache is EMPTY — this boot would fetch live" >&2
    exit 1
  fi
  cp -a /seed/. /data/
  # itzg drops to uid/gid 1000 (its default; compose sets no UID/GID override), and
  # this copy runs as root, so hand the files over or the server cannot read them.
  chown -R 1000:1000 /data
  echo "seeded $n bootstrap files into /data"
'

# A trial's instrument, as this run observes it (spec-0149 §8): the image the
# compose service resolves to, by the digest the daemon recorded for it, and
# the server jar the bootstrap cache holds and seeds, by its SHA-256. `delvec
# trial` compares both with the plan's, and a run that observed anything else
# keeps no verdict. `unobserved` when a member cannot be read.
if [ -n "$trial" ]; then
  # Each list is captured whole and its first line taken by expansion: a
  # `head` on the right of a pipe would end its producer early under pipefail.
  image_ref="$("${COMPOSE[@]}" config --images "$service" 2>/dev/null || true)"
  image_ref="${image_ref%%$'\n'*}"
  image_digest="$(docker image inspect --format '{{range .RepoDigests}}{{println .}}{{end}}' "$image_ref" 2>/dev/null \
    | sed -n 's/^.*@\(sha256:[0-9a-f]\{64\}\)$/\1/p' || true)"
  image_digest="${image_digest%%$'\n'*}"
  jar="$(find "$cache" -maxdepth 1 -type f -name 'minecraft_server.*.jar' || true)"
  jar="${jar%%$'\n'*}"
  jar_sha=""
  if [ -n "$jar" ]; then
    if command -v sha256sum >/dev/null 2>&1; then jar_sha="$(sha256sum "$jar")"; else jar_sha="$(shasum -a 256 "$jar")"; fi
    jar_sha="${jar_sha%% *}"
  fi
  echo "==> packtest: instrument: toolserver_image=${image_digest:-unobserved} server_jar_sha256=${jar_sha:-unobserved}"
fi

runlog="$(mktemp)"
trap 'rm -f "$runlog"; cleanup' EXIT
echo "==> packtest: heap ceiling $heap_max; $bound; an OutOfMemoryError ends the run at once"
set +e
"${COMPOSE[@]}" up --abort-on-container-exit --exit-code-from "$service" >"$runlog" 2>&1 &
up_pid=$!
tail -n +1 -f "$runlog" &
tail_pid=$!
trap 'kill "$tail_pid" 2>/dev/null; rm -f "$runlog"; cleanup' EXIT
dw_server_watch "$up_pid" "$runlog" "$timeout"
verdict=$?
if [ "$verdict" -ne 0 ]; then
  echo "==> packtest: stopping project '$project' (watch verdict $verdict)"
  "${COMPOSE[@]}" kill >/dev/null 2>&1
fi
wait "$up_pid"
rc=$?
# A run that finished by itself with an OOM in its log is still an OOM run: the
# suite ran over a world missing whatever failed to load.
if [ "$verdict" -eq 0 ] && dw_server_log_file_shows_oom "$runlog"; then verdict=10; fi
sleep 1
kill "$tail_pid" 2>/dev/null
wait "$tail_pid" 2>/dev/null
set -e
case "$verdict" in
  10)
    echo "::error::packtest in '$project': $(dw_server_oom_advice)" >&2
    rc=125
    ;;
  11)
    echo "::error::packtest in '$project' was still running after ${timeout}s and was stopped —" >&2
    echo "  a hang, not a verdict on the tests. Read the log above from the top." >&2
    rc=124
    ;;
esac

# BINDING (CLAUDE.md: a green gate that binds to nothing is VACUOUS). The seed is
# only worth anything if the boot actually used it, so assert the server took the
# cache-hit path and performed NO live bootstrap fetch. A seed that silently missed
# would leave this ladder exactly as fragile as before while reporting success.
boot_log="$(cat "$runlog")"
# Positive binding: itzg says so out loud when the pinned launcher is already
# provisioned locally. Its ABSENCE means the boot went to meta.fabricmc.net.
case "$boot_log" in
  *"is already available"*) : ;;
  *)
    if [ "$rc" -eq 0 ]; then
      echo "::error::the seeded PackTest boot in '$project' never reported a locally" >&2
      echo "  provisioned Fabric launcher — FABRIC_LAUNCHER_VERSION did not match the" >&2
      echo "  pinned image, so this boot resolved it over the network." >&2
      rc=1
    fi
    ;;
esac
# BINDING: the heap the JVM actually got, in itzg's own words. The ceiling comes
# from the shared entrypoint (the build's server/resources.properties heap-max,
# never below versions.toml [server].heap_max); a server that reports anything
# else was not given it, and a pass on itzg's 1G is a pass that the next larger
# campaign turns into a hang.
case "$boot_log" in
  *"and max to $heap_max"*) : ;;
  *)
    echo "::error::the PackTest server in '$project' never reported the heap ceiling" >&2
    echo "  $heap_max (itzg: 'Setting initial memory to ... and max to $heap_max') — the" >&2
    echo "  default in validation/world-settings-entrypoint.sh did not reach the JVM." >&2
    if [ "$rc" -eq 0 ]; then rc=1; fi
    ;;
esac
fetched=""
for marker in "Downloading Minecraft server" "Downloading library " "Downloading required files"; do
  case "$boot_log" in *"$marker"*) fetched="$fetched  - $marker"$'\n' ;; esac
done
if [ -n "$fetched" ]; then
  echo "::error::the seeded PackTest boot in '$project' STILL performed a live bootstrap fetch:" >&2
  printf '%s' "$fetched" >&2
  echo "  The bootstrap cache did not bind. Re-run validation/server-bootstrap-cache.sh --force;" >&2
  echo "  if it persists, the pinned toolserver image's baked Fabric launcher has moved." >&2
  rc=1
fi

# BINDING: what the pinned server refused to load. PackTest counts some refused
# resources into the exit code and names none of them; a registry that does not
# load ends the server with no count at all. The shared rule
# (`tools/lib/load-check.sh`) reads the server's own words from this run's log,
# names every refused resource, and states what it bound to; a run whose log
# never reached the loading report, or whose tree ships a kind with no resource,
# is red as well, because a clean list over nothing is not a pass.
# shellcheck disable=SC2086 # `load_packs` is a list of names without spaces
if [ "$verdict" -eq 0 ]; then
  if ! dw_load_check "$build_dir" "$runlog" $load_packs; then
    echo "::error::the pinned server refused resources of the build in '$project' at load (named above), or the load check bound to nothing" >&2
    if [ "$rc" -eq 0 ]; then rc=1; fi
  fi
fi

echo "==> packtest: tearing down project '$project'"
"$here/fresh-volumes.sh" --project "$project"
rm -f "$runlog"
trap - EXIT

if [ "$verdict" -eq 10 ]; then
  echo "::error:: PackTest did not run in project '$project' over '$output': the server ran out of heap (exit $rc)" >&2
elif [ "$verdict" -eq 11 ]; then
  echo "::error:: PackTest did not finish in project '$project' over '$output': stopped at ${timeout}s (exit $rc)" >&2
elif [ "$rc" -ne 0 ]; then
  echo "::error:: PackTest FAILED in project '$project' over '$output' (exit $rc = failed tests)" >&2
else
  echo "==> packtest PASSED (project '$project', tree '$output'; 0 live bootstrap fetches)"
fi
exit "$rc"
