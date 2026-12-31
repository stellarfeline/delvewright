# ADR-0042: One tree is proven once — a check is recorded against the tree it judged, a release stands on those records instead of an approval, and one workflow publishes the three lines

- **Status**: Accepted
- **Date**: 2026-12-30
- **Source**: the requirement that a release repeats no check another run already
  made of the same tree, and that no person's click stands in a release; the run
  timings below, read with `gh run view <run> --json jobs`, and the trees of the
  commits those runs judged, read with `git rev-parse <commit>^{tree}`.
- **Supersedes, in part**: ADR-0026 §1 (one approval authorises both publishes);
  ADR-0017 §4's required reviewer, in what is left of it; ADR-0028 §4's three
  workflows and their environment-gated tag, §5's separate plugin workflow, and
  §6's separate workflow and approval for the format crate, with the rule that an
  engine release refuses while the format crate is unpublished. ADR-0026 §2 and
  §3 (a draft publishes nothing; the irreversible act first), ADR-0028's tags,
  notes and Latest, and "a merge never publishes" stand.

## Context

`main` accepts a pull request only when it is up to date with `main`, so the
merge preview its checks ran on and the commit `main` receives have the same
tree. The same workflow then ran again, whole, on that tree. For the two
releases measured:

| Tree | Pull request's run | Run of the push to `main` |
|---|---|---|
| `delvec` 1.20.0 | 203 min, 1158 runner-min | 158 min, 1178 runner-min |
| `delvec` 1.19.2 | 184 min, 1381 runner-min | 183 min, 1251 runner-min |

The release then proved the same tree's crates publishable three more times: the
preflight and the gated job each ran the publishability gate (10 and 11 min on
1.20.0), and the upload verified the tarball twice in one process. A delve
release in the content repository ran its whole ladder in a dry run and again on
the tag of the same commit (113 and 114 min; 176 and 200 min).

The approval in front of the publishing jobs held 1.20.0 for about 61 and 254
minutes. What it proved is that a person clicked. The person had no more to read
than the run already stated.

## Decision

### 1. A proof belongs to a tree

A run records the questions it asks and the tree it asks them of; how it ended is
read from the run itself, never from the record. A question is proven when the
newest finished run that asked it of exactly this tree, with exactly this
workflow file, ended green. `tools/lib/tree_proof.py` is the one implementation.

Everything else is no proof, and the question is asked in full: no record, an
expired one, a record of another tree or another revision of the workflow, a run
that is unfinished, cancelled, skipped, of another workflow or from a fork. A
newer run that asked the question and ended red withdraws the proof. A record
that cannot be read makes everything run.

The proof is asked by question, not by run: a pull request skips the groups its
change cannot reach, a skip answers nothing, and the push runs exactly those.

### 2. A question names everything its answer depends on

A tree hash covers the tree. A group in `.github/ci-reach.toml` whose answer
depends on something else says so:

- `outside`: a registry, a remote's tags, history. It runs on every push.
- `parent`: the emission baseline compares a tree with its first parent's, so
  the parent's tree is part of the question's name.
- `saves`: it asks nothing. A pull request can restore only a build cache a run
  on `main` saved, so the jobs that save one run on `main` when a fetched
  dependency or the toolchain moved, and the rest of the suite does not.

A delve's ladder reads an engine release, its rig and its images besides the
content tree, so its question carries the engine tag, commit and archive sha256
and the digest of every image.

### 3. A release stands on the proofs

Every job that publishes first runs `tools/ci/assert-proven-on-main.py`: the
commit is on `main`, the run of its own push to `main` is green, and every
question of the reach table is proven for its tree. An unreadable answer is a
refusal. Nothing in the release asks those questions again. There is no
approval: a release is dispatched, and it publishes or it refuses.

`tools/ci/check-release-guard.py` binds the guard to every job that declares an
environment, and `tools/ci/check-release-publish-gate.py` to every job that
performs a publishing act. The registry credential stays on the `crates-io`
environment, whose deployment rule admits `main` alone. That rule is a GitHub
setting, and nothing in the tree can see it.

### 4. One workflow publishes the three lines

`release.yml` takes a commit on `main`, reads the three versions it states, asks
the registry and GitHub which are unreleased, and publishes those in dependency
order: the shelf into a draft, the format crate, the engine, the plugin. The five
archives are built once, and the format crate is no longer a release to remember
first. A line can be left out by name; an engine whose format crate is unreleased
cannot.

An upload builds its tarball once, against the registry, and the index must then
serve the sha256 of those bytes.

### 5. What is asked twice on purpose

- The five linked archives. CI type-checks every target on one host and links
  none; the linked archives are the shipped bytes.
- The engine's tarball built against crates.io. Before the format crate is
  published, no job can build it.
- The format crate's comparison with the registry, when the engine is released
  and the version is already served: the registry may have changed since the push.

## Consequences

- **A loosening, stated as one: the second sample is lost.** Running the suite
  again on `main` sometimes caught an intermittent failure the pull request's run
  had passed: one push run in the measured set went red in a PackTest suite on a
  tree whose pull request was green. Such a failure is now seen once per tree and
  can reach `main`, and a release, unseen. No hidden retry replaces it. An
  intermittent red is an under-specified test and is repaired as one.
- **A loosening, stated as one: no person stands between a dispatch and
  crates.io.** Anyone who may dispatch a workflow may release a commit of `main`
  whose checks are green.
- A record is an artifact written by a workflow of this repository. Whoever can
  push a branch and run a workflow here can forge one; the guard defends against
  mistakes, not against a writer of the repository.
- A record lives 90 days. An older commit is released after `ci.yml`, run by
  hand on a branch at that commit, is green, or not at all; a commit from before the records cannot be
  released by `release.yml`.
- A push to `main` is no longer cancelled by the next one: a commit whose run was
  cancelled could not be released.
- A failed engine release leaves a draft. If the format crate was owed too, it may
  already be published; that is a complete release of its own line.

## Revisit triggers

- An intermittent failure reaches a release that a second run would have caught.
- `main` stops requiring an up-to-date branch: the trees stop matching, and every
  push runs in full.
- A second repository consumes `tree_proof.py` other than from an engine release's
  checkout.
