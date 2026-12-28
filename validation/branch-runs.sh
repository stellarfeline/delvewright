#!/usr/bin/env bash
# Branch runs (spec-0025 §3, spec-0108 §6.4): walk every row of the branch plan
# the tier selects — each row a STORY WORLD, a dialogue selection and a
# participation (`world/<k>`) — each in its own FRESH world, and merge the
# per-world run reports into one report. A row the harness cannot walk (its
# witness needs an act no step kind performs) and a declared branch no world
# realizes are named in that report with their reasons.
#
#   EULA=TRUE validation/branch-runs.sh --project dw-<id>        # release tier: all branches
#   EULA=TRUE DELVEWRIGHT_BRANCHES=branch/bolt validation/branch-runs.sh --project dw-<id>
#
# ## Why one world per branch
#
# A delve's progress is party state that only ever moves forward: an objective
# completed stays completed, a flag set stays set. There is no "replay the
# campaign" — so a second branch needs a second WORLD, not a second pass over the
# same server. This script is that loop: tear the stack down to verified-clean
# volumes (fresh-volumes.sh), bring it up, drive ONE branch, keep its report,
# repeat. `run.ts` therefore drives exactly one branch per invocation, and its
# report names every OTHER branch with the reason it did not run there.
#
# ## What it proves
#
# Green = every branch this tier selected was walked to its ending, and the merged
# report (`run-out/branch-runs.json`) says so branch by branch. A branch the tier
# skipped is in that report too, with its reason — spec-0025's rule that a skipped
# branch is NAMED, never silent, is what makes the artifact readable as coverage.
# Beside each unwalked world stand the endings it would reach and the walked
# worlds that reach them; an ending no walked world reaches is red, unless a
# world this tier left out can walk to it.
#
# The selection itself comes from `harness/src/branch-select.ts`, i.e. from the
# same code the run uses, so a tier can never select a branch the run then refuses.
#
# ## Isolation
#
# `--project <id>` (or `DW_COMPOSE_PROJECT`) is REQUIRED. `compose.yaml` pins no
# container name and publishes no host port, and the image tag this loop builds
# into follows the project too (`validation/lib/delve-image.sh`) — so the compose
# project is the ONLY name this ladder has, and it is a complete one: two
# branch-run loops on one host are independent, with no mutex and no queueing. An
# invocation without an id fails here rather than landing in compose's default
# project (`validation`), a shared name by another route.
#
# ## Concurrency
#
# The worlds are independent, so they run side by side: `--jobs N` (or
# `DELVEWRIGHT_BRANCH_JOBS`) at most at once. Each world is its own compose
# project, `<project>-<world slug>` — its own server, bot, network and world
# volume, no host port — torn down to verified-clean before and after it runs.
# The images are built ONCE, under `<project>`, and every world boots them
# (`up --no-build`): one image per ladder, not one per world. Each world's
# compose output goes to its own log, `<out>/branch-<slug>.log`, and its
# verdict is printed in the plan's order once every world has landed. Worlds
# start one at a time: the next once the last reads placed.
#
# Unset, N is the most worlds the Docker host fits at their worst case
# (`dw_branch_jobs_fit`, validation/lib/branch-jobs.sh). A declared N is used as
# given and printed beside that fit. A world's server that falls behind the
# clock once its bot is walking — the vanilla `Can't keep up!` warning — is
# named on its verdict line:
# a run under load is a run whose verdict a boat ride or a timed window may owe
# to the load, so N is chosen below where that line appears. A world whose
# server stood still (the vanilla watchdog halted it, or its bot heard no
# keepalive) while the host held swap — the host's memory sampled through the
# world's server every 5 s, and the crash report's own reading — is reported
# UNPROVEN with the host's numbers, never as a failure of its path
# (`dw_host_overload`, validation/lib/branch-jobs.sh). It still fails the ladder.
set -euo pipefail

cd "$(dirname "$0")/.."
here="validation"

usage() {
  cat >&2 <<'USAGE'
usage: EULA=TRUE validation/branch-runs.sh --project <compose-project>
                                           [--out <dir>] [--jobs <n>]

  --project  REQUIRED (or DW_COMPOSE_PROJECT). The compose project this ladder
             owns; distinct per concurrent ladder, no default.
  --out      Where merged + per-branch reports are filed (default
             validation/run-out/<project>; DW_RUN_OUT does the same).
  --jobs     How many worlds run at once (or DELVEWRIGHT_BRANCH_JOBS); unset,
             the most the Docker host fits at their worst case.
USAGE
  exit 2
}

PROJECT="${DW_COMPOSE_PROJECT:-}"
RUN_OUT="${DW_RUN_OUT:-}"
JOBS="${DELVEWRIGHT_BRANCH_JOBS:-}"
while [ $# -gt 0 ]; do
  case "$1" in
    --project|-p) [ $# -ge 2 ] || usage; PROJECT="$2"; shift 2 ;;
    --out)        [ $# -ge 2 ] || usage; RUN_OUT="$2"; shift 2 ;;
    --jobs|-j)    [ $# -ge 2 ] || usage; JOBS="$2"; shift 2 ;;
    -h|--help) usage ;;
    *) echo "branch-runs: unknown argument '$1'" >&2; usage ;;
  esac
done
if [ -z "$PROJECT" ]; then
  echo "branch-runs: --project <compose-project> is REQUIRED — two ladders sharing" >&2
  echo "  compose's default project would collide on volumes and tear each other down." >&2
  usage
fi
: "${EULA:?set EULA=TRUE to accept the Mojang EULA (https://aka.ms/MinecraftEULA)}"

# ONE variable, ONE base. This script cd's to the engine ROOT, so a relative
# DELVE_OUTPUT read here named `<root>/<value>` -- while the compose invocation
# below inherits the same variable and compose resolves a relative context
# against the COMPOSE FILE's directory, which is validation/. One relative value
# therefore named two different trees: the plan was checked in one and the
# server booted from the other, with nothing anywhere saying so. bot-run.sh and
# packtest-run.sh both resolve against validation/; this now matches them, and
# the value is exported absolute so compose cannot re-resolve it a third way.
# The DEFAULT is unchanged: `validation/delve-output` from the root and
# `./delve-output` from validation/ are the same directory.
case "${DELVE_OUTPUT:-}" in
  "")  OUT="$PWD/validation/delve-output" ;;
  /*)  OUT="$DELVE_OUTPUT" ;;
  *)   OUT="$PWD/validation/${DELVE_OUTPUT#./}" ;;
esac
export DELVE_OUTPUT="$OUT"
PLAN="$OUT/validation/branch-plan.json"
[ -n "$RUN_OUT" ] || RUN_OUT="validation/run-out/$PROJECT"
# Where the compose bot actually writes its report. The mount follows DW_BOT_OUT
# (a path relative to the compose file), and it is scoped to this project so two
# concurrent loops from one checkout cannot overwrite each other's reports.
# Reports are read from here and FILED under $RUN_OUT — before the split, a
# custom DW_RUN_OUT silently lost every per-branch report.
# A sub-directory this script owns: the ladder runs `bot-run.sh` under the same
# project first, and its `run-out/<project>/run-report.json` is the record the
# staging gate reads, so nothing here may write or delete that file.
BOT_OUT="$here/run-out/$PROJECT/branch-bot"
export DW_BOT_OUT="./run-out/$PROJECT/branch-bot"
# The Dockerfile lives beside compose.yaml, never beside the build tree. Left to
# compose's default it is resolved relative to the CONTEXT, so any tree outside
# validation/ fails with `failed to read dockerfile`. bot-run.sh exports this;
# this script runs the same `validate` profile with `up --build` and was missed
# when that fix landed -- the fix enumerated the scripts that call compose
# rather than the directory that holds them.
# ABSOLUTE, and that is the whole point: compose resolves a RELATIVE
# `dockerfile` against the build CONTEXT, so `$here` -- which is the bare
# string "validation" in this script -- would become <build tree>/validation
# and fail as `lstat <tree>/validation: no such file or directory`. bot-run.sh
# computes an absolute $here and did not show this; the first version of this
# export was proven with an absolute value and therefore proved nothing about
# what this script actually exports.
export DELVE_DOCKERFILE="$PWD/validation/Dockerfile.delve"
# The image TAG is the third Docker-global name, after the container name and the
# host port — and the one this script was still leaking. It runs the SAME
# `validate` profile with `up --build` as bot-run.sh, so with DELVE_IMAGE unset it
# built its tree into the shared `delvewright/delve:local` while claiming, in the
# header above, that the compose project is "a complete" name. The rule lives in
# one place now, and check-compose-isolation.py fails a compose `up --build` here
# that does not call it.
# shellcheck source=validation/lib/delve-image.sh
. "$here/lib/delve-image.sh"
dw_export_delve_image "$PROJECT"
# The OOM rule every server this engine starts shares (tools/lib/server-heap.sh).
# shellcheck source=tools/lib/server-heap.sh
. "$here/../tools/lib/server-heap.sh"
# How many worlds the Docker host fits at once (validation/lib/branch-jobs.sh).
# shellcheck source=validation/lib/branch-jobs.sh
. "$here/lib/branch-jobs.sh"
TIER="${DELVEWRIGHT_BRANCHES:-all}"

COMPOSE=(docker compose -p "$PROJECT" -f "$here/compose.yaml" --profile validate)

if [ ! -f "$PLAN" ]; then
  echo "::error:: $PLAN not found — this build declares no narrative branches." >&2
  echo "  Build a campaign with stage-4 branch_points first (delvec build … -o $OUT)." >&2
  exit 2
fi

echo "==> tier: DELVEWRIGHT_BRANCHES=$TIER"
selected="$(DELVEWRIGHT_BRANCHES="$TIER" node harness/src/branch-select.ts "$OUT/critical-path.json")"
if [ -z "$selected" ]; then
  echo "::error:: the tier selected no branch to run" >&2
  exit 1
fi
echo "==> selected: $(echo "$selected" | tr '\n' ' ')"

mkdir -p "$RUN_OUT" "$BOT_OUT"
MERGED="$RUN_OUT/branch-runs.json"
rm -f "$MERGED" "$BOT_OUT/run-report.json"

n_selected="$(printf '%s\n' "$selected" | grep -c .)"
fit="$(dw_branch_jobs_fit "$OUT")"
why="$(dw_branch_jobs_why "$OUT")"
if [ -z "$JOBS" ]; then
  JOBS="$fit"
  echo "==> jobs: $JOBS world(s) at once, the Docker host's worst-case fit ($why)"
else
  case "$JOBS" in
    ''|*[!0-9]*|0) echo "branch-runs: --jobs must be a positive integer, got '$JOBS'" >&2; exit 2 ;;
  esac
  echo "==> jobs: $JOBS world(s) at once, as declared; the worst-case fit is $fit ($why)"
fi
[ "$JOBS" -le "$n_selected" ] || JOBS="$n_selected"

# Every world's own project, `<project>-<slug>`.
world_project() {
  printf '%s-%s\n' "$PROJECT" "$(printf '%s' "$1" | tr '/' '-')"
}
# The teardown on exit reaches every world's project and the ladder's own,
# which holds the images.
cleanup() {
  local b
  while IFS= read -r b; do
    [ -n "$b" ] || continue
    "$here/fresh-volumes.sh" --project "$(world_project "$b")" >/dev/null 2>&1 || true
  done <<SELECTED
$selected
SELECTED
  "$here/fresh-volumes.sh" --project "$PROJECT" >/dev/null 2>&1 || true
}
stop_worlds() {
  local p
  for p in $(jobs -p); do kill "$p" 2>/dev/null || true; done
  wait 2>/dev/null || true
  cleanup
}
trap stop_worlds EXIT

# The images, once: the delve under `DELVE_IMAGE`, the bot under
# `DELVE_BOT_IMAGE`, both named for this ladder's project
# (`dw_export_delve_image`) and booted by every world.
echo "==> images: built once for $n_selected world(s)"
"$here/fresh-volumes.sh" --project "$PROJECT"
"${COMPOSE[@]}" build server bot

# The host's memory while world project $1 runs, one `dw_host_memory_sample`
# line every 5 s into $2, read through the world's server container; ends with
# the process $3 (the world's compose run).
sample_host() {
  local wp="$1" out="$2" owner="$3" cid
  while kill -0 "$owner" 2>/dev/null; do
    cid="$(docker compose -p "$wp" -f "$here/compose.yaml" --profile validate ps -q server 2>/dev/null || true)"
    cid="${cid%%$'\n'*}"
    [ -z "$cid" ] || dw_host_memory_sample "$cid" >>"$out" || true
    sleep 5
  done
}

# One world, start to verdict, in its own project. Leaves `<slug>.rc` (the
# compose exit code), `<slug>.infra` (why no report was written, when none
# was), `<slug>.host` (the host verdict, when the server stood still because
# the host could not hold it: `dw_host_overload`), `<slug>.mem` (the host's
# memory over the run) and `<slug>.lag` (the server's `Can't keep up!` lines)
# in $RUN_OUT, and files the bot's report as `run-report-<slug>.json`.
run_world() {
  local branch="$1" slug wp bot_rel bot_dir report log rc server_log oom t0 up sampler host
  slug="$(printf '%s' "$branch" | tr '/' '-')"
  wp="$(world_project "$branch")"
  bot_rel="./run-out/$PROJECT/branch-bot/$slug"
  bot_dir="$here/${bot_rel#./}"
  report="$RUN_OUT/run-report-$slug.json"
  log="$RUN_OUT/branch-$slug.log"
  rm -f "$report" "$bot_dir/run-report.json" "$RUN_OUT/$slug.rc" "$RUN_OUT/$slug.infra" "$RUN_OUT/$slug.lag" \
    "$RUN_OUT/$slug.host" "$RUN_OUT/$slug.mem"
  mkdir -p "$bot_dir"
  t0="$(date +%s)"
  echo "==> ${branch}: fresh world (project $wp)" >"$log"
  if ! "$here/fresh-volumes.sh" --project "$wp" >>"$log" 2>&1; then
    echo "$branch=1, its project could not be made fresh" >"$RUN_OUT/$slug.infra"
    echo 1 >"$RUN_OUT/$slug.rc"
    return 0
  fi
  echo "==> ${branch}: run" >>"$log"
  set +e
  DW_BOT_OUT="$bot_rel" DELVEWRIGHT_BRANCH="$branch" DELVEWRIGHT_BRANCHES="$TIER" \
    docker compose -p "$wp" -f "$here/compose.yaml" --profile validate \
    up --no-build --abort-on-container-exit --exit-code-from bot >>"$log" 2>&1 &
  up=$!
  sample_host "$wp" "$RUN_OUT/$slug.mem" "$up" &
  sampler=$!
  wait "$up"
  rc=$?
  # An OOM'd server takes the bot down before spawn, and the bot's exit says
  # nothing about why; the server's own log does, read before the teardown
  # removes it. The same log says whether the server fell behind the clock.
  server_log="$(docker compose -p "$wp" -f "$here/compose.yaml" --profile validate logs --no-color server 2>&1)"
  kill "$sampler" 2>/dev/null
  wait "$sampler" 2>/dev/null
  set -e
  # Only once the bot walks its first leg: the first join's placement and
  # setup fall behind on every world, alone or not (two lines, about 6 s and
  # 16 s, on each sequential world of the town, the second just after the
  # bot reads the world placed), and are not the load this asks about.
  awk '/^bot-1 .*\[leg\] /{p=1} p && /Can.t keep up!/' "$log" >"$RUN_OUT/$slug.lag" || true
  oom=0
  if dw_server_log_shows_oom "$server_log"; then
    oom=1
    echo "::error:: branch $branch: $(dw_server_oom_advice)" >>"$log"
    [ "$rc" -ne 0 ] || rc=1
  fi
  # A server that stood still while the host was swapping failed nothing of
  # the path: the world is a host verdict, whatever the bot said after it.
  if [ "$rc" -ne 0 ] && host="$(dw_host_overload "$server_log" "$log" "$RUN_OUT/$slug.mem" "$JOBS" "$OUT")"; then
    echo "::error:: branch $branch: $host" >>"$log"
    printf '%s=%s\n' "$branch" "$host" >"$RUN_OUT/$slug.host"
  fi
  # The bot writes into its world's mounted directory; file its copy under
  # the world's name in $RUN_OUT so the merge can read them all back.
  if [ -f "$bot_dir/run-report.json" ]; then
    mv "$bot_dir/run-report.json" "$report"
  elif [ "$oom" = 1 ]; then
    echo "$branch=$rc, and the server log shows $DW_SERVER_OOM_MARKER (out of Java heap)" >"$RUN_OUT/$slug.infra"
  else
    echo "$branch=$rc" >"$RUN_OUT/$slug.infra"
  fi
  "$here/fresh-volumes.sh" --project "$wp" >>"$log" 2>&1 || true
  echo "==> ${branch}: exit $rc after $(( $(date +%s) - t0 ))s" >>"$log"
  echo "$rc" >"$RUN_OUT/$slug.rc"
}

t_all="$(date +%s)"
while IFS= read -r branch; do
  [ -n "$branch" ] || continue
  # bash 3.2 has no `wait -n`: the running worlds are counted until one ends.
  while [ "$(jobs -rp | grep -c .)" -ge "$JOBS" ]; do
    sleep 5
  done
  slug="$(printf '%s' "$branch" | tr '/' '-')"
  rm -f "$RUN_OUT/$slug.rc" "$RUN_OUT/branch-$slug.log"
  echo "==> ${branch}: started (project $(world_project "$branch"))"
  run_world "$branch" &
  # A world's first join places its whole map, the heaviest stretch it runs:
  # eight placing at once held a server's tick past the 60 s watchdog, which
  # shut it down under its bot. So the next world starts once this one reads
  # placed (the bot's own `[placement]` line) or has ended.
  until grep -qF "[placement] the world is placed" "$RUN_OUT/branch-$slug.log" 2>/dev/null ||
    [ -f "$RUN_OUT/$slug.rc" ]; do
    sleep 5
  done
done <<SELECTED
$selected
SELECTED
wait

status=0
reports=()
# Branches whose compose run exited without writing ANY run report — an INFRA
# failure (server never booted, bot never connected, mount broken), which is a
# different fact from a red run and from a tier skip, and must render as one.
# Entries are `branch=exit-code`.
infra=()
# Branches whose run wrote a report and still exited non-zero: a run-level
# check outside the report's stages (the sculk ear's verdict) failed it, and
# the exit code is the verdict. Entries are `branch=exit-code`.
exited=()
# Branches whose server stood still because the host could not hold it
# (`dw_host_overload`): unproven, and not a verdict on the path. Entries are
# `branch=reason`.
host=()
# Every verdict, in the plan's order.
while IFS= read -r branch; do
  [ -n "$branch" ] || continue
  slug="$(printf '%s' "$branch" | tr '/' '-')"
  report="$RUN_OUT/run-report-$slug.json"
  rc="$(cat "$RUN_OUT/$slug.rc" 2>/dev/null || echo 1)"
  if [ -f "$report" ]; then
    reports+=("$report")
    [ "$rc" -eq 0 ] || exited+=("$branch=$rc")
  fi
  if [ -f "$RUN_OUT/$slug.infra" ]; then infra+=("$(cat "$RUN_OUT/$slug.infra")"); fi
  if [ -f "$RUN_OUT/$slug.host" ]; then host+=("$(cat "$RUN_OUT/$slug.host")"); fi
  lag="$(grep -c . "$RUN_OUT/$slug.lag" 2>/dev/null || true)"
  lag_note=""
  [ "${lag:-0}" = 0 ] || lag_note=", and its server fell behind the clock ${lag} time(s)"
  if [ -f "$RUN_OUT/$slug.host" ]; then
    echo "::error:: branch $branch UNPROVEN (exit $rc) — $(cut -d= -f2- "$RUN_OUT/$slug.host") — $RUN_OUT/branch-$slug.log"
    status=1
  elif [ "$rc" -ne 0 ]; then
    echo "::error:: branch $branch FAILED (exit $rc)$lag_note — $RUN_OUT/branch-$slug.log"
    tail -n 40 "$RUN_OUT/branch-$slug.log" 2>/dev/null | sed 's/^/    /' || true
    status=1
  else
    echo "==> ${branch}: PASSED$lag_note"
  fi
done <<SELECTED
$selected
SELECTED
echo "==> $n_selected world(s), $JOBS at once, in $(( $(date +%s) - t_all ))s"

echo
echo "==> merging per-branch reports into $MERGED"
# `${reports[@]+…}`: bash 3.2 (the dev environment's /bin/bash) treats an empty
# array's `[@]` expansion as an unbound variable under `set -u`. A run where every
# branch failed before writing a report must still reach the merge and SAY so —
# crashing here would hide the very thing this artifact exists to show.
# `DW_INFRA` carries the attempted-but-reportless branches (`branch=exit-code`
# lines): those rows must render as INFRA failures — distinct from a red run
# (the bot walked and failed a step) and from a tier skip (never attempted) —
# and no other session's "skipped" row may paper over them.
DW_INFRA="$(printf '%s\n' ${infra[@]+"${infra[@]}"})" \
DW_HOST="$(printf '%s\n' ${host[@]+"${host[@]}"})" \
DW_EXITED="$(printf '%s\n' ${exited[@]+"${exited[@]}"})" \
DW_SELECTED="$selected" \
python3 - "$MERGED" "$PLAN" ${reports[@]+"${reports[@]}"} <<'PY' || status=1
import json, os, sys
sys.stdout.reconfigure(newline="\n")  # CRLF-proof: tools/ci/check-python-shell-newlines.py

merged_path, plan_path, *report_paths = sys.argv[1:]
plan = json.load(open(plan_path))
infra = dict(
    line.split("=", 1)
    for line in os.environ.get("DW_INFRA", "").splitlines()
    if "=" in line
)
# Start from the PLAN, not from the reports: a branch whose run produced no report
# at all must still appear. An absent branch is the exact failure mode spec-0025
# exists to end — coverage you cannot see is coverage you do not have.
rows = {
    b["id"]: {
        "branch": b["id"],
        "ran": False,
        "passed": False,
        "reason": "no run report was produced for this branch",
        "chronicle": b["chronicle"],
        "endings": b["endings"],
        "entry_commands": [],
    }
    for b in plan["branches"]
}
exited = dict(
    line.split("=", 1)
    for line in os.environ.get("DW_EXITED", "").splitlines()
    if "=" in line
)
for branch, rc in infra.items():
    if branch in rows:
        rows[branch]["infra_failed"] = True
        rows[branch]["reason"] = (
            f"INFRA FAILURE: the compose run exited {rc} without writing a run "
            f"report — the server or bot never produced a result, so this is a "
            f"validation-infrastructure fault, not a branch verdict"
        )
tier = "all"
for p in report_paths:
    report = json.load(open(p))
    section = report.get("branches")
    if section is None:
        continue
    tier = section.get("tier", tier)
    for row in section["outcomes"]:
        # Only the session that DROVE a branch may claim it; every other session
        # lists it as unrun, and those rows must not overwrite the real result —
        # nor an infra-failure row, whose absence of a report is the finding.
        current = rows[row["branch"]]
        if row["ran"]:
            # The build the run walked, as the bot stamped it: what the staging
            # gate binds this row to (`--branch-runs`).
            row = dict(row, manifest_sha256=(report.get("build") or {}).get("manifest_sha256"))
            # The plays the world performed (spec-0150 §6), carried whole: the
            # staging gate joins them to the premises. A report with no `plays`
            # record leaves the key absent, never an empty one.
            if "plays" in report:
                row["plays"] = report["plays"]
        if row["ran"] or (not current["ran"] and not current.get("infra_failed")):
            rows[row["branch"]] = row

# spec-0108 §4.3: a declared branch no story world realizes is named, never
# silent — DW0482 already failed the build for it.
for bid in plan.get("branches_unrealized", []):
    rows[bid] = {
        "branch": bid,
        "ran": False,
        "passed": False,
        "reason": "unrealized: no story world realizes this declared branch (see DW0482)",
        "chronicle": None,
        "endings": [],
        "entry_commands": [],
    }
# A world whose server stood still because the host could not hold it is
# unproven, whatever its bot reported after the stall: the row is the host's
# verdict, never the path's, and never a pass.
for line in os.environ.get("DW_HOST", "").splitlines():
    if "=" not in line:
        continue
    branch, why = line.split("=", 1)
    if branch in rows:
        rows[branch] = dict(
            rows[branch], ran=False, passed=False, infra_failed=True, host_overloaded=True, reason=why
        )
# A run that walked its branch and still exited non-zero failed on a check
# its report does not carry as a stage: the exit code is the verdict, so the
# row is never a pass (the staging gate reads `passed`).
for branch, rc in exited.items():
    row = rows.get(branch)
    if row is not None and row.get("passed"):
        rows[branch] = dict(
            row,
            passed=False,
            reason=f"the run exited {rc} after its walk: a run-level check failed (see its log)",
        )
order = [b["id"] for b in plan["branches"]] + list(plan.get("branches_unrealized", []))
# Every ending a world of the plan reaches, and who proves it: a world walked to
# a pass. One no such world reaches is `unreached`, and the ladder is red; one
# only a world this tier left out reaches is `left-to-tier`, that tier's to walk.
selected = set(os.environ.get("DW_SELECTED", "").split())
endings = {}
for b in plan["branches"]:
    for e in b["endings"]:
        rec = endings.setdefault(e, {"ending": e, "walked_by": [], "not_walked": [], "left_out": []})
        if rows[b["id"]]["passed"]:
            rec["walked_by"].append(b["id"])
        elif b.get("path") is not None and b["id"] not in selected:
            rec["left_out"].append(b["id"])
        else:
            rec["not_walked"].append(b["id"])
for rec in endings.values():
    rec["state"] = "walked" if rec["walked_by"] else "left-to-tier" if rec["left_out"] else "unreached"
merged = {"version": 1, "campaign_id": plan["campaign_id"], "tier": tier,
          "branches": [rows[i] for i in order], "endings": list(endings.values())}
with open(merged_path, "w") as fh:
    json.dump(merged, fh, indent=2)
    fh.write("\n")

for row in merged["branches"]:
    if row["passed"]:
        state = "RAN/passed"
    elif row["ran"]:
        state = "RAN/FAILED"
    elif row.get("host_overloaded"):
        state = "HOST-OVERLOADED"
    elif row.get("infra_failed"):
        state = "INFRA-FAILED"
    else:
        state = "skipped"
    # spec-0108 §6.5: a world that ran an act by mock says so, with the count.
    mocked = row.get("mocked") or []
    mock_note = f" — {len(mocked)} mocked: {', '.join(mocked)}" if mocked else ""
    print(f"  {row['branch']}: {state}{mock_note}" + ("" if row["ran"] else f" — {row['reason']}"))
    if not row["ran"]:
        told = [
            f"{e} ({'walked by ' + ', '.join(endings[e]['walked_by']) if endings[e]['walked_by'] else 'no walked world reaches it'})"
            for e in row.get("endings") or []
            if e in endings
        ]
        print(f"    would reach: {'; '.join(told) or 'no ending'}")
count = lambda s: sum(r["state"] == s for r in endings.values())
print(
    f"  endings: {count('walked')} of {len(endings)} reached by a walked world; "
    f"{count('left-to-tier')} left to another tier; {count('unreached')} unreached"
)
bad = [r for r in endings.values() if r["state"] == "unreached"]
for r in bad:
    print(
        f"::error:: {r['ending']}: no walked world reaches it — only {', '.join(r['not_walked'])}, "
        "not walked to a pass"
    )
sys.exit(1 if bad else 0)
PY

exit "$status"
