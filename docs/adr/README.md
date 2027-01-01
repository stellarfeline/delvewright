# ADR Index

Architecture Decision Records. Sequential, immutable once Accepted — supersede, don't
edit. Template at the bottom.

| # | Title | Status |
|---|-------|--------|
| [0001](0001-dsl-compiler-datapack.md) | Campaign DSL → deterministic compiler → datapack | Accepted |
| [0002](0002-staged-dsl.md) | Staged, dependency-driven DSL | Accepted |
| [0003](0003-vanilla-first.md) | Vanilla-first gameplay; mods in tooling layer only | Accepted |
| [0004](0004-prefab-jigsaw.md) | Prefab library assembled via vanilla jigsaw | Accepted |
| [0005](0005-two-layer-validation.md) | Two-layer validation (static + dynamic) | Accepted |
| [0006](0006-determinism.md) | Determinism as a hard invariant | Accepted |
| [0007](0007-monorepo-licensing.md) | Monorepo; GPL code, separately-licensed content | Accepted |
| [0008](0008-ci-as-arbiter.md) | Spec-driven development; CI as sole arbiter | Accepted |
| [0009](0009-pinned-mc-version.md) | Pinned Minecraft version: 1.21.11 | Accepted |
| [0010](0010-oci-packaging.md) | Delves ship as versioned OCI images | Accepted |
| [0011](0011-compiler-foundation.md) | Compiler foundation: Rust-native + mecha CI cross-check | Accepted |
| [0012](0012-product-form-claude-code-skill.md) | Product form: Claude Code skill front-end | Accepted |
| [0013](0013-prefab-license-allowlist.md) | Expanded prefab license allowlist (+MIT/Apache/GPL) | Accepted |
| [0014](0014-creator-distribution.md) | Creator distribution: plugin install, content repo as workdir | Accepted (M4; the working-directory bullet and the compose-rig clause refined by ADR-0027) |
| [0015](0015-schema-promotion-policy.md) | Schema promotion: composition first; native only via second-campaign or machine-proof gate | Accepted; the version-fence idiom clause superseded by ADR-0024 |
| [0016](0016-three-layer-versioning.md) | Three-layer versioning: format, engine, skill | Accepted; §Decision item 1 (old formats always compile) superseded by ADR-0024; item 2's tag shape and item 3's unreleased skill version superseded by ADR-0028 |
| [0017](0017-toolchain-distribution.md) | Toolchain distribution: `cargo install delvec`, release shelf, CI-only publishing | Accepted (§3 and the musl targets superseded by ADR-0023; install default superseded by ADR-0023; §4's mechanism half superseded by ADR-0026; §4's tag shape superseded by ADR-0028; §4's reviewer superseded by ADR-0042) |
| [0018](0018-creator-toolchain-and-the-ir-hatch.md) | Creator toolchain: cargo as a prerequisite, one authoring crate, the escape hatch at the grammar IR | Accepted (§2–§3 prerequisite posture superseded by ADR-0023) |
| [0019](0019-java-edition-bedrock-shelved.md) | Java edition stays; a Bedrock backend is shelved | Accepted |
| [0020](0020-map-design-pipeline.md) | The spatial contract — declared spaces and edges, checked against the emitted bytes | Superseded by ADR-0022 |
| [0021](0021-creator-toolchain-rederived.md) | Creator toolchain re-derived: one distributed binary, registry Nucleation, off-the-shelf viewer core | Superseded by ADR-0023 |
| [0022](0022-the-map-is-planned-before-it-is-built.md) | The map is planned before it is built — the whole-first pipeline | Accepted |
| [0023](0023-creator-toolchain-as-decided.md) | The creator toolchain as decided: one `delvec` is the delve creator, archive-first acquisition, source-build floor, lazy-loaded externals | Accepted; §6 superseded by ADR-0025 |
| [0024](0024-one-dsl-version.md) | One `dsl_version` — the engine accepts exactly the number it implements | Accepted |
| [0025](0025-one-package.md) | One package — `delvec` is the engine, `delvewright-dsl` is the format, and nothing else is published | Accepted |
| [0026](0026-one-approval-two-platforms.md) | One approval authorises both platforms — an engine release reaches crates.io and the GitHub Release together, or neither | Accepted; §4's open question closed by ADR-0028; §1's approval superseded by ADR-0042 |
| [0027](0027-the-content-repository-is-optional-and-the-rig-is-reached-not-carried.md) | The content repository is an optional clone, and the plugin reaches the engine tree instead of carrying pieces of it | Accepted |
| [0028](0028-three-things-released-by-name.md) | Three things, each released by its name and its version: `<name>--v<semver>` tags for `delvec`, `delvewright-dsl` and the `delvewright` plugin | Superseded in part by ADR-0033 (§5) and by ADR-0036 (§2's notes); §3 superseded by ADR-0029; §4–§6's three workflows and approvals superseded by ADR-0042 |
| [0029](0029-the-page-ships-at-a-tag.md) | The page ships at a tag — the marketplace serves the plugin from the engine release the page pins | Superseded in part by ADR-0038 (§1, §2, §5) |
| [0031](0031-a-module-per-object-class.md) | A module per object class — no file that every feature touches | Proposed |
| [0032](0032-one-map-route.md) | One map route — a site is a plan of scenes, and a scene is drawn whole | Accepted |
| [0033](0033-the-plugin-version-is-the-engine-release-it-ships-at.md) | The plugin's version is the engine release it ships at: derived and checked, the pin names the unborn tag, the plugin release writes no branch | Superseded by ADR-0038 |
| [0034](0034-the-gallery-baseline-is-computed-in-ci.md) | The gallery emission baseline is computed in CI from the merge base and the head, both built from source; only the expected-warnings ledger is committed | Accepted |
| [0036](0036-a-release-notes-are-a-summary-not-the-merged-list.md) | A Release's notes are a summary written before the release — a `RELEASE-NOTES.md` entry the workflows judge and publish — never the list of merged pull-request titles | Accepted |
| [0037](0037-peak-memory-is-bounded-in-map-size.md) | Peak memory is bounded in map size: every whole-map stage runs over a chunked world store with a fixed working set, and the engine states a build's resource cost before it starts | Proposed |
| [0038](0038-the-plugin-is-released-on-its-own-version.md) | The plugin is released on its own version: the marketplace serves the plugin root at the plugin's tag, the page pins the engine it is proven on, and a plugin release needs no engine release | Accepted |
| [0040](0040-a-check-only-reads.md) | A check only reads: emission never takes a check's result, one entry point answers where a body can be, and a look build runs no check | Accepted |
| [0041](0041-authored-functions-checks-that-report-and-building-what-changed.md) | A creator makes anything the pinned game supports, the proofs read one model of it, and every fact in that model is read, bounded or stated — the engine's knowledge limits what it proves unaided, never what may be made | Draft |
| [0042](0042-one-tree-is-proven-once.md) | One tree is proven once: a check is recorded against the tree it judged, a release stands on those records instead of an approval, and one workflow publishes the three lines | Accepted |
| [0043](0043-a-fight-is-data.md) | A fight is data: one model of fighters, actions, gauges and hits, compiled to the pinned game, from which a heavy stamina-bound fighter and a fast cancelling one both come as configuration | Proposed |

## Template

```markdown
# ADR-NNNN: Title

- **Status**: Proposed | Accepted | Superseded by ADR-XXXX
- **Date**: YYYY-MM-DD
- **Source**: who/what decided this

## Context
## Decision
## Consequences
## Revisit triggers   (optional: concrete conditions under which to reopen)
```
