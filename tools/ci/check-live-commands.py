#!/usr/bin/env python3
"""Nothing in this repo may speak to a Minecraft server without being able to hear it.

A command whose response nobody reads cannot fail — and three sites
proved it. `crates/delvec/src/admit/gallery.rs` emitted four legacy camelCase gamerules
and an out-of-range `text_opacity:255b`; 1.21.11 refused `admit:load` and
`admit:finish` in their entirety, so the gallery world booted with no objectives,
nothing forceloaded and nothing placed, and every test stayed green.
`tools/spike-jump-arc/measure.mjs at 84f364997d24` set `gamerule fallDamage false` one line above
a comment asserting the bot took no fall damage. `validation/warden-probe.sh`
built its pad with `doMobSpawning` and `randomTickSpeed`. None of the three read
a reply.

Three checks, the first two driven by a PINNED artifact rather than a list somebody typed:

1. **A live command site imports the repo's one rejection rule.** Any shell/Node
   file that invokes `rcon-cli` must reach it through `tools/lib/rcon.sh` or
   `tools/lib/rcon.mjs`, whose business is knowing what a refusal looks like. The
   rule existed, correct, inside ONE spike; the two sites that needed it next had
   nothing to reuse, which is what this check makes impossible to repeat.

2. **A `gamerule` line names a rule the pinned server actually has.** The
   accepted identifiers are read out of the vendored 1.21.11 Brigadier tree
   (`crates/delvec/data/commands-1.21.11.json`) — the same artifact the
   compiler validates every emitted line against — so this cannot drift from the
   pin, and it needs no maintained list of "the bad old names".

3. **A server boot over a built datapack reads what the server refused.** Any
   shell file that boots the tool server (the `packtest` or the `trial`
   compose profile) sources
   `tools/lib/load-check.sh` and calls `dw_load_check`, the one reading of the
   server's refusals at load (spec-0144 §8); a run nobody reads cannot fail.

Exit 0 clean, 1 with findings. Both checks print their binding count: a check
that matched nothing is a finding, not a pass (CLAUDE.md).
"""

from __future__ import annotations

import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
COMMAND_TREE = ROOT / "crates/delvec/data/commands-1.21.11.json"

# The only two files allowed to name `rcon-cli`: they ARE the shared rule.
CHANNELS = {"tools/lib/rcon.sh", "tools/lib/rcon.mjs"}
# How a file declares it is using that rule.
CHANNEL_MARKERS = ("tools/lib/rcon.sh", "lib/rcon.mjs")

# Frozen lab records. `docs/experiments/` holds the scripts EXACTLY as they were
# run, beside the evidence they produced; rewriting one would make the recorded
# result irreproducible from the recorded method, which is worse than the stale
# identifier it contains. The M2 jigsaw harness raises `maxCommandChainLength`,
# a name 1.21.11 rejects — noted in that experiment's README as a limitation of
# the record, not silently corrected here.
ALLOWLIST = {
    "docs/experiments/": "frozen experiment records — the script as it was run, beside its evidence",
}

# The one legitimate reason to write a rejected command down: a NEGATIVE fixture,
# the red half of a red->green proof. It must say so on the line, with a reason,
# and every honoured exemption is printed — an override nobody can see is how a
# convenient override becomes a habit.
EXEMPT = re.compile(r"check-live-commands: allow \(([^)]+)\)")

SCAN_SUFFIXES = (".sh", ".mjs", ".js", ".ts", ".rs", ".mcfunction", ".bash")
LINE_COMMENT = {
    ".sh": "#",
    ".bash": "#",
    ".mcfunction": "#",
    ".mjs": "//",
    ".js": "//",
    ".ts": "//",
    ".rs": "//",
}


def tracked_files() -> list[str]:
    out = subprocess.run(
        ["git", "-C", str(ROOT), "ls-files"],
        check=True,
        capture_output=True,
        text=True,
    ).stdout
    return [p for p in out.splitlines() if p]


def allowed(path: str) -> str | None:
    for prefix, reason in ALLOWLIST.items():
        if path.startswith(prefix):
            return reason
    return None


def strip_comment(line: str, suffix: str) -> str:
    """Drop a line comment. Conservative on purpose: it can only ever hide a
    violation, never invent one."""
    marker = LINE_COMMENT.get(suffix)
    if not marker:
        return line
    i = line.find(marker)
    return line if i < 0 else line[:i]


def gamerule_registry() -> set[str]:
    """Every `/gamerule` identifier the pinned server accepts, from its own tree."""
    tree = json.loads(COMMAND_TREE.read_text())
    children = tree["children"]["gamerule"]["children"]
    return {name.removeprefix("minecraft:") for name in children}


# A call that reaches the server THROUGH the shared rule: the shell functions
# `dw_rcon`, `dw_rcon_probe`, `dw_rcon_ready`, and the Node `rconChannel(...)`.
# These are the sites rule (1) exists to protect; a raw `rcon-cli` is the thing it
# refuses, and by design there are none left to judge.
CHANNEL_CALL = re.compile(r"\bdw_rcon(?:_probe|_ready)?\b|\brconChannel\(")


def check_channels(files: list[str]) -> tuple[list[str], int, int, int]:
    """Every live-command site reaches the server through the shared rule.

    Returns `(findings, judged, exempt, sites)`:

    * `judged`: files outside the allowlist that name `rcon-cli`, each held to the
      rule;
    * `exempt`: allowlisted files that name it, which the rule does not judge and
      which are therefore never part of what it binds to;
    * `sites`: calls through the shared rule in judged files, the sites the rule
      protects. Zero raw `rcon-cli` sites is the intended state, so the binding that
      can go vacuous is this one: a rule with no call site on the channel has
      nothing left to protect.
    """
    findings: list[str] = []
    judged = 0
    exempt = 0
    sites = 0
    for path in files:
        if path in CHANNELS or Path(path).suffix not in (".sh", ".mjs", ".js", ".ts", ".bash"):
            continue
        text = (ROOT / path).read_text(errors="replace")
        suffix = Path(path).suffix
        lines = [(n, line) for n, line in enumerate(text.splitlines(), 1)]
        hits = [(n, line) for n, line in lines if "rcon-cli" in strip_comment(line, suffix)]
        calls = sum(1 for _, line in lines if CHANNEL_CALL.search(strip_comment(line, suffix)))
        if allowed(path):
            if hits:
                exempt += 1
            continue
        sites += calls
        if not hits:
            continue
        judged += 1
        if any(marker in text for marker in CHANNEL_MARKERS):
            continue
        n, line = hits[0]
        findings.append(
            f"{path}:{n}: invokes `rcon-cli` without the shared rejection rule\n"
            f"    {line.strip()}\n"
            f"    A reply nobody reads cannot fail. Source `tools/lib/rcon.sh` "
            f"(shell) or import `tools/lib/rcon.mjs` (node) and send through it: "
            f"`dw_rcon`/`run` asserts the server accepted the command, "
            f"`dw_rcon_probe`/`probe` is the deliberate unjudged form."
        )
    return findings, judged, exempt, sites


def check_gamerules(
    files: list[str], registry: set[str]
) -> tuple[list[str], int, list[str]]:
    """Every `gamerule <name>` names a rule the pinned 1.21.11 server has."""
    findings: list[str] = []
    exemptions: list[str] = []
    bound = 0
    # A `gamerule` COMMAND, not the English word: the identifier must be followed
    # by a value the rule could take (`true`/`false`/an integer). Prose — "the
    # gamerule registry", "`setup.mcfunction`'s gamerule block" — never is, and a
    # dynamic name (`gamerule ${g}`) is a probe this check cannot and should not
    # judge. The cost of the narrowing is a bare `gamerule <name>` QUERY with a
    # literal legacy name, which no site in this repo writes.
    pattern = re.compile(
        r"gamerule\s+((?:minecraft:)?[A-Za-z][A-Za-z0-9_]*)\s+(?:true|false|-?\d+)\b"
    )
    for path in files:
        suffix = Path(path).suffix
        if suffix not in SCAN_SUFFIXES:
            continue
        text = (ROOT / path).read_text(errors="replace")
        if "gamerule" not in text:
            continue
        for n, line in enumerate(text.splitlines(), 1):
            for name in pattern.findall(strip_comment(line, suffix)):
                bound += 1
                bare = name.removeprefix("minecraft:")
                if bare in registry:
                    continue
                if allowed(path):
                    continue
                exempt = EXEMPT.search(line)
                if exempt:
                    exemptions.append(f"{path}:{n}: `gamerule {name}` — {exempt.group(1)}")
                    continue
                findings.append(
                    f"{path}:{n}: `gamerule {name}` is not a rule on Minecraft 1.21.11\n"
                    f"    {line.strip()}\n"
                    f"    The pin renamed the whole registry to snake_case and reworded "
                    f"several rules; the old spelling answers \"Incorrect argument for "
                    f"command\" and changes nothing. The accepted names are the literal "
                    f"children of `gamerule` in crates/delvec/data/commands-1.21.11.json."
                )
    return findings, bound, exemptions


# The rejection rule has to exist twice — shell tools source `rcon.sh`, Node
# tools import `rcon.mjs` — and two copies of one truth is exactly the shape the
# rest of this file exists to prevent. So the two are compared, not trusted:
# every reply shape one knows, the other must know.
SHAPE = re.compile(r'"(?:\^|\*)?([A-Z][^"*|^]{4,})"|\|\^?([A-Z][^"|^]{4,})')


def rejection_shapes(text: str) -> set[str]:
    """The reply prefixes a rejection rule recognises, however it spells them."""
    shapes: set[str] = set()
    for a, b in SHAPE.findall(text):
        s = (a or b).strip()
        # Drop the shell's trailing glob and the regex's closing paren.
        s = s.removesuffix("*").removesuffix(")").strip()
        if s and not s.startswith(("shellcheck", "http")):
            shapes.add(s)
    return shapes


def check_rule_parity() -> tuple[list[str], int]:
    """`rcon.sh`'s list and `rcon.mjs`'s list recognise the same refusals."""
    sh = (ROOT / "tools/lib/rcon.sh").read_text()
    mjs = (ROOT / "tools/lib/rcon.mjs").read_text()
    # Only the rule bodies, never the surrounding prose.
    sh_body = sh.split("dw_rcon_rejected()", 1)[-1].split("\n}", 1)[0]
    mjs_body = mjs.split("export const REJECTION", 1)[-1].split(");", 1)[0]
    a, b = rejection_shapes(sh_body), rejection_shapes(mjs_body)
    bound = len(a | b)
    if a == b:
        return [], bound
    only_sh, only_mjs = sorted(a - b), sorted(b - a)
    lines = [
        "tools/lib/rcon.sh and tools/lib/rcon.mjs disagree about what a refusal is\n"
        f"    only rcon.sh:  {only_sh or '(none)'}\n"
        f"    only rcon.mjs: {only_mjs or '(none)'}\n"
        "    Every private copy of this rule that has ever been found was silent "
        "on exactly the refusals its own run never provoked — the shell half and "
        "the Node half are two copies of one truth and drift the same way. Widen "
        "whichever is short; a shape is removed only when the pinned server stops "
        "producing it."
    ]
    return lines, bound


# A readiness poll waits on the server's own answer. `dw_rcon_probe` folds stderr
# into its reply, so "the probe printed something" is satisfied by its own error
# text (`Failed to connect to RCON server`) on the first attempt, always.
# Two shapes are refused: a NON-EMPTY test over a probe, and a probe/`.probe` of
# `list` (the one command such a poll asks). A poll waits on an answer only the
# server gives: the image's healthcheck (`condition: service_healthy`), the
# server log's `Done (` line, or a probe compared against the one reply it is
# waiting for.
NONEMPTY_PROBE = re.compile(r'-n\s+"\$\(\s*dw_rcon_probe\b')
PROBE_OF_LIST = re.compile(r'(?:dw_rcon_probe\s+\S+\s+"?list"?\s*[)|;\s]|\.probe\(\s*["\'`]list["\'`])')


def check_readiness(files: list[str]) -> tuple[list[str], int]:
    """No readiness poll reads the probe's bytes. Returns (findings, files examined)."""
    findings: list[str] = []
    bound = 0
    for path in files:
        suffix = Path(path).suffix
        if path in CHANNELS or suffix not in (".sh", ".mjs", ".js", ".ts", ".bash"):
            continue
        if allowed(path):
            continue
        bound += 1
        text = (ROOT / path).read_text(errors="replace")
        for n, raw in enumerate(text.splitlines(), 1):
            line = strip_comment(raw, suffix)
            if NONEMPTY_PROBE.search(line) or PROBE_OF_LIST.search(line):
                findings.append(
                    f"{path}:{n}: a readiness poll that reads the probe's bytes, not the server's answer\n"
                    f"    {raw.strip()}\n"
                    f"    `dw_rcon_probe` folds stderr into its reply, so its own error text "
                    f"satisfies a non-empty test on the first attempt. Wait on an answer only "
                    f"the server gives: the image's healthcheck (`condition: service_healthy`), "
                    f"the server log's `Done (` line, or a probe compared against the one "
                    f"reply the poll is waiting for."
                )
    return findings, bound


# A boot of the tool server over a built tree: the profile name on a compose
# invocation, the PackTest suite's (`packtest`) or a play's trial's (`trial`).
# Only a shell file can boot it.
PACKTEST_BOOT = re.compile(r"--profile(?:\s+|=)(?:packtest|trial)\b")
LOAD_RULE = "tools/lib/load-check.sh"
LOAD_CALL = re.compile(r"\bdw_load_check\b")


def check_load_readers(files: list[str]) -> tuple[list[str], int]:
    """Every file that boots the PackTest runner reads its log through the load rule.

    Returns `(findings, booted)`: `booted` is the number of files that boot the
    runner, the sites the rule protects. The rule's own file is never a boot site.
    """
    findings: list[str] = []
    booted = 0
    for path in files:
        if path == LOAD_RULE or Path(path).suffix not in (".sh", ".bash"):
            continue
        text = (ROOT / path).read_text(errors="replace")
        code = "\n".join(strip_comment(line, ".sh") for line in text.splitlines())
        if not PACKTEST_BOOT.search(code):
            continue
        booted += 1
        if LOAD_RULE in text and LOAD_CALL.search(code):
            continue
        findings.append(
            f"{path}: boots the tool server (`packtest` or `trial` profile) without reading the server's refusals\n"
            f"    The pinned server says at load which resource of the datapack it dropped; "
            f"PackTest counts some into its exit code and names none. Source `{LOAD_RULE}` and "
            f"call `dw_load_check <build-dir> <log-file>` over the run's log."
        )
    return findings, booted


def main() -> int:
    files = tracked_files()
    registry = gamerule_registry()
    if len(registry) < 50:
        print(
            f"check-live-commands: only {len(registry)} gamerule identifiers read from "
            f"{COMMAND_TREE.relative_to(ROOT)} — the tree is not what this check thinks it is",
            file=sys.stderr,
        )
        return 1

    channel_findings, judged, exempt_files, channel_sites = check_channels(files)
    gamerule_findings, gamerule_bound, exemptions = check_gamerules(files, registry)
    parity_findings, parity_bound = check_rule_parity()
    ready_findings, ready_bound = check_readiness(files)
    load_findings, load_bound = check_load_readers(files)

    print(
        f"check-live-commands: {judged} file(s) judged for a raw rcon-cli "
        f"({exempt_files} more exempt and not counted), {channel_sites} call site(s) on the shared rule; "
        f"{gamerule_bound} `gamerule` line(s) checked against "
        f"{len(registry)} pinned identifiers; "
        f"{parity_bound} refusal shape(s) compared across the two rule halves; "
        f"{ready_bound} shell/node file(s) read for a poll on the probe's bytes; "
        f"{load_bound} file(s) booting the tool server (packtest or trial profile) held to the load rule"
    )
    for e in exemptions:
        print(f"check-live-commands: exempt — {e}")
    if channel_sites == 0 or gamerule_bound == 0 or parity_bound == 0 or ready_bound == 0 or load_bound == 0:
        print(
            "check-live-commands: a check that binds to nothing is vacuous — "
            "expected live command sites, gamerule lines and refusal shapes to exist",
            file=sys.stderr,
        )
        return 1

    findings = channel_findings + gamerule_findings + parity_findings + ready_findings + load_findings
    for f in findings:
        print(f"check-live-commands: {f}", file=sys.stderr)
    if findings:
        print(f"check-live-commands: {len(findings)} finding(s)", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
