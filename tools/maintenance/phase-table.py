#!/usr/bin/env python3
"""Fold one measured `delvec build` into spec-0152 §1's tables.

The instrument every measurement of spec-0152 is taken with (§11). A build is
measured as §1 says: GNU `time -v` around it, `DELVEC_PHASE_TIMING` set, and a
loop reading `VmRSS` from `/proc/<pid>/status` once a second beside it. That
leaves, under one name:

    <name>.err    the stamped stderr: `[t=+W s cpu=C s thr=N] ...` lines
    <name>.rss    one sample a line: `<epoch> <VmRSS kB> [<VmHWM kB> <threads>]`
    <name>.start  the epoch the build was started at
    <name>.time   GNU `time -v`'s report (optional: the second reading)

A phase's wall and CPU are the differences of the stamps at its two marks; its
check seconds are the sum of the `check ... ran in N ms` marks inside it; its
peak is the largest sample between its marks (a second either side). Printed:

- the build's wall, CPU and mean cores, and the two readings side by side —
  GNU `time`'s wall against the last stamp, its maximum resident set against
  the largest sample;
- the fourteen phases of a build, with wall, share, cores, check seconds and
  peak (§1's cold table);
- the same build folded into ten phases, with wall, share and peak (§1's
  no-edit table), each label carrying the figures it names;
- the checks by prefix and ranked, the document checks among them;
- every `fact <id> fingerprinted in N ms` line, summed, and the longest;
- the stored derivations' lines (`derivation <id> derived|kept ...`).

    python3 tools/maintenance/phase-table.py <dir>/<name> [--host-cores N] [--rank-over S]

A phase whose start mark is absent (every check of it kept) is folded into the
one after it, and its label says so. Reads only the files named; writes
nothing. Never run by CI or a build.
"""
import argparse
import math
import re
import sys

STAMP = re.compile(r'^\[t=\+([0-9.]+)s cpu=([0-9.]+)s thr=(\d+)\] (.*)$')
CHECK = re.compile(r'phase: check (\S+) ran in (\d+) ms')
PRINT = re.compile(r'phase: fact (\S+) fingerprinted in (\d+) ms')
STORED = re.compile(r'phase: derivation (\S+) (derived|kept) in (\d+) ms, value (\d+) bytes')

# The fourteen phases: label, and the mark each starts at (None: the start).
PHASES = [
    ('Load, parse, validate, analyse, plan', None),
    ('Assemble; the pristine world judged', r'phase: emit: start'),
    ('Edit replay, {batches} batches', r'phase: edit replay: start'),
    ('Judged columns, cost', r'phase: edit replay: done'),
    ('The frames closure (`mayhold::closure_of`)', r'phase: closure: start'),
    ('Holders, relight, stances, links, seats, population', r'phase: closure: done'),
    ('Assemblies, blockout battery', r'phase: assemblies: start'),
    ('World checks before the shut ways', r'phase: declaration proofs: start'),
    ('Shut ways learned, stake, pacing', r'phase: shut ways learned: start'),
    ('Routes, story worlds, exported paths, lanes', r'phase: critical path routes: start'),
    ('Guidance, emission, the first tree checks', r'phase: datapack emission \+ guidance: start'),
    ('Render plan and review worlds', r'phase: check tree/critical-path (ran|kept)'),
    ('The remaining tree checks', r'phase: check tree/render-plan (ran|kept)'),
    ('Write the tree, exit', r'phase: emit: done'),
]

WORDS = ['no', 'one', 'two', 'three', 'four', 'five', 'six', 'seven', 'eight', 'nine', 'ten',
         'eleven', 'twelve']


def word(n):
    return WORDS[n] if 0 <= n < len(WORDS) else str(n)


def s(x):
    """Seconds as §1 writes them: one decimal, thousands separated."""
    return f'{x:,.1f}'


def mmss(x):
    m, sec = divmod(int(round(x)), 60)
    return f'{m}:{sec:02d}'


def gb(kb):
    return f'{kb / 1e6:.2f} GB'


def read(name):
    rows = []
    with open(name + '.err', errors='replace') as f:
        for line in f:
            m = STAMP.match(line.rstrip('\n'))
            if m:
                rows.append((float(m[1]), float(m[2]), int(m[3]), m[4]))
    if not rows:
        sys.exit(f'{name}.err holds no stamped line: was DELVEC_PHASE_TIMING set?')
    start = float(open(name + '.start').read())
    rss = []
    with open(name + '.rss') as f:
        for line in f:
            p = line.split()
            if len(p) >= 2:
                rss.append((float(p[0]) - start, int(p[1])))
    if not rss:
        sys.exit(f'{name}.rss holds no sample')
    timev = {}
    try:
        with open(name + '.time') as f:
            for line in f:
                k, _, v = line.strip().partition(': ')
                timev[k] = v
    except FileNotFoundError:
        pass
    return rows, rss, timev


def gnu_wall(timev):
    v = timev.get('Elapsed (wall clock) time (h:mm:ss or m:ss)')
    if not v:
        return None
    parts = [float(p) for p in v.split(':')]
    total = 0.0
    for p in parts:
        total = total * 60 + p
    return total


def cuts_of(rows, end, endc):
    cuts = []
    at = 0
    for label, pat in PHASES:
        if pat is None:
            cuts.append([label, 0.0, 0.0, False])
            continue
        for i in range(at, len(rows)):
            if re.match(pat, rows[i][3]):
                cuts.append([label, rows[i][0], rows[i][1], False])
                at = i
                break
        else:
            cuts.append([label, None, None, True])
    for i in range(len(cuts) - 1, -1, -1):
        if cuts[i][1] is None:
            nx = cuts[i + 1] if i + 1 < len(cuts) else [None, end, endc, False]
            cuts[i][1], cuts[i][2] = nx[1], nx[2]
    out = []
    for i, (label, t, c, missing) in enumerate(cuts):
        t2, c2 = (cuts[i + 1][1], cuts[i + 1][2]) if i + 1 < len(cuts) else (end, endc)
        out.append((label, t, c, t2, c2, missing))
    return out


def checks_in(rows, t, t2):
    total = 0.0
    for rt, _, _, rx in rows:
        if t < rt <= t2:
            m = CHECK.match(rx)
            if m:
                total += int(m[2]) / 1000
    return total


def peak_in(rss, t, t2):
    return max((r for tt, r in rss if t - 1 <= tt <= t2 + 1), default=0)


def longest_gap(rows, t, t2):
    """The longest stretch between two consecutive stamps inside a phase, and
    its cores."""
    best = (0.0, 0.0)
    inside = [r for r in rows if t <= r[0] <= t2]
    for a, b in zip(inside, inside[1:]):
        w = b[0] - a[0]
        if w > best[0]:
            best = (w, (b[1] - a[1]) / w if w else 0.0)
    return best


def main():
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('name', help='the measured build: <dir>/<name>, without an extension')
    ap.add_argument('--host-cores', type=int, help='the host\'s cores, for the mean-cores line')
    ap.add_argument('--rank-over', type=float, default=20.0,
                    help='rank every check whose runs sum to at least this many seconds')
    a = ap.parse_args()
    rows, rss, timev = read(a.name)
    end, endc = rows[-1][0], rows[-1][1]
    peak_kb = max(r for _, r in rss)
    peak_at = max(rss, key=lambda r: r[1])[0]
    of = f' of {a.host_cores}' if a.host_cores else ''
    print(f'{a.name}: wall {s(end)} s ({mmss(end)}), {s(endc)} CPU seconds, {endc / end:.2f} cores'
          f'{of} on the mean; largest sample {gb(peak_kb)} at t={peak_at:.0f} s, {len(rss)} samples')
    gw = gnu_wall(timev)
    gm = timev.get('Maximum resident set size (kbytes)')
    if gw is not None and gm:
        print(f'two readings: GNU time wall {s(gw)} s against the last stamp {s(end)} s; its '
              f'maximum resident set {int(gm):,} kB against the largest sample {gb(peak_kb)}')

    batches = sum(1 for *_, x in rows if re.match(r'phase: check build/edit-batch (ran|kept)', x))
    cuts = cuts_of(rows, end, endc)

    print()
    print('| Phase | Wall | Share | Cores | In checks | Peak RSS |')
    print('|---|---|---|---|---|---|')
    for label, t, c, t2, c2, missing in cuts:
        w = t2 - t
        chk = checks_in(rows, t, t2)
        label = label.format(batches=word(batches))
        if missing:
            label += ' (no mark: every check of it kept)'
        cores = (c2 - c) / w if w else 0.0
        print(f'| {label} | {s(w)} s | {100 * w / end:.1f}% | {cores:.1f} | '
              f'{(s(chk) + " s") if chk else "0"} | {gb(peak_in(rss, t, t2))} |')

    # The same build in ten phases.
    def span(i, j):
        return cuts[i][1], cuts[j][3]

    first_checks = checks_in(rows, *span(0, 0))
    asm_done = next((r[0] for r in rows if r[3] == 'phase: assemble: done'), None)
    t1, t1e = span(1, 1)
    asm = (asm_done - t1) if asm_done is not None else None
    em_t, em_e = span(10, 10)
    gap, gap_cores = longest_gap(rows, em_t, em_e)
    ten = [
        (f'Load, parse, validate, analyse, plan (the document checks, {s(first_checks)} s)', 0, 0),
        (f'Assemble ({s(asm)} s); the pristine world fingerprinted ({s(t1e - asm_done)} s)'
         if asm is not None else 'Assemble; the pristine world fingerprinted', 1, 1),
        (f'Edit replay: {word(batches)} batches laid, each batch\'s two worlds fingerprinted', 2, 2),
        ('Judged columns, cost', 3, 3),
        ('The frames closure', 4, 4),
        ('Holders, relight, stances, links, seats, population', 5, 5),
        ('World block: derivations alone', 6, 9),
        (f'Guidance and emission ({s(gap)} s of it one stretch on {word(round(gap_cores))} core'
         f'{"s" if round(gap_cores) != 1 else ""})', 10, 10),
        ('The tree checks\' traces verified', 11, 12),
        ('Write the tree, exit', 13, 13),
    ]
    print()
    print('| Phase | Wall | Share | Peak RSS |')
    print('|---|---|---|---|')
    for label, i, j in ten:
        t, t2 = span(i, j)
        w = t2 - t
        print(f'| {label} | {s(w)} s | {100 * w / end:.1f}% | {gb(peak_in(rss, t, t2))} |')

    # The checks.
    per = {}
    for *_, x in rows:
        m = CHECK.match(x)
        if m:
            e = per.setdefault(m[1], [0.0, 0])
            e[0] += int(m[2]) / 1000
            e[1] += 1
    total = sum(v[0] for v in per.values())
    by_prefix = {}
    for k, v in per.items():
        p = k.split('/')[0] + '/'
        by_prefix[p] = by_prefix.get(p, 0.0) + v[0]
    print()
    print(f'Checks, the document checks among them, are {s(total)} s, {100 * total / end:.1f}% of '
          'the wall: ' + ', '.join(f'`{p}` {s(v)} s' for p, v in
                                   sorted(by_prefix.items(), key=lambda kv: -kv[1])
                                   if round(v, 1) > 0) + '.')
    ranked = sorted(per.items(), key=lambda kv: -kv[1][0])
    over = [(k, v) for k, v in ranked if v[0] >= a.rank_over]
    rest = [v[0] for k, v in ranked if v[0] < a.rank_over]
    if over:
        parts = []
        for k, (secs, n) in over:
            parts.append(f'`{k}` {s(secs)} s' + (f' over {n} runs' if n > 1 else ''))
        tail = f'; no other run is over {math.ceil(max(rest))} s' if rest else ''
        print('Ranked: ' + ', '.join(parts) + tail + '.')
    kept = sum(1 for *_, x in rows if re.match(r'phase: check \S+ kept$', x))
    print(f'{sum(v[1] for v in per.values())} check run(s) ran, {kept} kept.')

    # The fingerprints.
    prints = [(m[1], int(m[2])) for *_, x in rows for m in [PRINT.match(x)] if m]
    if prints:
        by = {}
        for k, ms in prints:
            e = by.setdefault(k, [0, 0])
            e[0] += ms
            e[1] += 1
        print()
        print(f'Fingerprints over 100 ms: {len(prints)} line(s), {s(sum(ms for _, ms in prints) / 1000)} s '
              'in all; by fact: ' + ', '.join(
                  f'`{k}` {s(v[0] / 1000)} s' + (f' over {v[1]}' if v[1] > 1 else '')
                  for k, v in sorted(by.items(), key=lambda kv: -kv[1][0])) + '.')
    else:
        print()
        print('Fingerprints over 100 ms: none.')
    stored = [m for *_, x in rows for m in [STORED.match(x)] if m]
    for m in stored:
        print(f'Stored derivation `{m[1]}`: {m[2]} in {s(int(m[3]) / 1000)} s, value {int(m[4]):,} bytes.')


if __name__ == '__main__':
    main()
