# Acknowledgements & attributions

Delvewright deliberately integrates prior art instead of reinventing it. This
page is the ledger: **every adopted library, ported
algorithm, and design-shaping research result is recorded here, in the PR that
adopts it.** SPDX ids verified against upstream at time of entry. Asset-level
attributions (prefabs, campaign media) live in the content repo
([`delvewright-campaigns`](https://github.com/stellarfeline/delvewright-campaigns):
`prefabs/LICENSE-ASSETS.md`, catalog cards) and are aggregated into each build's
`ATTRIBUTION` output — they are not duplicated here.

## Special thanks

- **[Luobo (@st2004tz)](https://github.com/st2004tz)** — funded the Claude Max
  subscription that powers this project's development. Delvewright is built
  end-to-end by Claude Code agents; this support quite literally keeps the
  workshop running.

## Tools & libraries (in use)

| Project | License | Role |
|---|---|---|
| [Nucleation](https://github.com/Schem-at/Nucleation) | MIT | Headless per-prefab rendering (`crates/delvec/src/render`; a crates.io dependency at the exact version `versions.toml [render]` records). Its camera is an orbit camera with no "place the eye here" input, so `render::gpu::fit_distance` **replicates** the projected-corner distance fit from `src/rendering/camera.rs` — a dozen lines of arithmetic — in order to invert it and stand a camera at a body's eye height inside a piece. MIT permits the copy (verified 2026-08-11 from the upstream `LICENSE`, MIT, Schem-at) and is one-way compatible into GPL-3.0-or-later. The replication is bounded and checked, not trusted: the version is pinned exactly, and `render::gpu::solve_eye_camera` measures the camera it builds through Nucleation's own `project_point` and refuses the render if the eye is not where it claims |
| [Lumenwright](https://github.com/stellarfeline/lumenwright) | GPL-3.0-or-later | **The renderer of every frame that has to look like Minecraft** — the review frames of a build, the campaign viewport, the showcase cameras and the whole-map panorama — linked into `delvec` as a library (`crates/delvec/src/compiler/view/frames.rs`; from crates.io at the exact version `versions.toml [render] lumenwright_version` records, 0.4.1, with its kernel `lumenwright-kernel` at the same version, `default-features = false, features = ["gpu"]`). It reads the creator's own client jar for textures and models, which it never redistributes. Licence verified at 0.4.1 from both published crates' `Cargo.toml` (`license = "GPL-3.0-or-later"`) and the repository's `LICENSE` at the tag `v0.4.1` |
| [rayon](https://github.com/rayon-rs/rayon) | MIT OR Apache-2.0 | The thread pool `delvec frames` hands the renderer's CPU backend, so a frame's thread count is the caller's (`--threads`). Licence verified 2026-10-16 from the crate's `Cargo.toml` at 1.12.0 |
| [libc](https://github.com/rust-lang/libc) | MIT OR Apache-2.0 | `getrusage` for the peak resident set `delvec frames` states on its binding line (unix only). Licence verified 2026-10-16 from the crate's `Cargo.toml` at 0.2 |
| [deepslate](https://github.com/misode/deepslate) | MIT | **The rendering core of the prefab review page** (`crates/delvec/src/compiler/view/viewer`, ADR-0021 §4): it reads the pinned client jar's own blockstate definitions, models and textures and draws real block geometry in the browser, replacing 1,069 lines of hand-written WebGL that drew every blockstate as a mean-colour box. Licence verified 2026-08-14 from the upstream `LICENSE` file ("MIT License", Copyright (c) 2021 Misode) and the npm metadata for `deepslate` 0.26.0 (`license: MIT`); MIT is one-way compatible into GPL-3.0-or-later. **Vendored, not forked**: `tools/maintenance/build-deepslate-bundle.sh` bundles it at a pinned version into `crates/delvec/src/compiler/view/viewer/deepslate.bundle.js` (two consecutive builds byte-identical), applying one **local patch** — upstream asks for `entity/banner/banner_base` and `entity/shield/shield_base_nopattern`, paths no Minecraft version has ever shipped, while 1.21.11 carries both at the jar's top level, so unpatched every banner and shield renders as the missing-texture checker. The defect is reported upstream; we look after our own build and undertake nothing further, and the patch is dropped rather than carried the moment a release supplies paths the jar has. **No game asset is redistributed**: the resources the page carries are extracted at build time from the creator's own EULA-gated client jar, which is never committed, cached or published. Nothing from it enters a shipped delve — the page is a validation artifact |
| [gl-matrix](https://github.com/toji/gl-matrix) | MIT | Matrix and vector arithmetic for the review page's camera, bundled alongside deepslate (which uses it for its own view matrices). Licence verified 2026-08-14 from the upstream `LICENSE` and the npm metadata for `gl-matrix` 3.4.4 |
| [pako](https://github.com/nodeca/pako) · [md5](https://github.com/pvorb/node-md5) · [charenc](https://github.com/pvorb/node-charenc) · [crypt](https://github.com/pvorb/node-crypt) · [is-buffer](https://github.com/feross/is-buffer) | MIT AND Zlib · BSD-3-Clause · BSD-3-Clause · BSD-3-Clause · MIT | deepslate's own runtime dependencies, and therefore bytes of the vendored bundle rather than separate adoptions. Licences verified 2026-08-14 from each package's `LICENSE` file or, where none ships (`charenc`, `crypt`), its `package.json` `license` field; all are in the ADR-0013 allowlist and one-way compatible into GPL-3.0-or-later. `tools/maintenance/build-deepslate-bundle.sh` prints this list from the lockfile on every rebuild, so a new transitive dependency cannot arrive unnamed |
| [esbuild](https://github.com/evanw/esbuild) | MIT | Bundles the above into the single file the page embeds (`tools/maintenance/build-deepslate-bundle.sh`). A build-time tool only: pinned by exact version, installed into a scratch directory, and no esbuild code is in the output. Licence verified 2026-08-14 from the npm metadata for `esbuild` 0.28.2 |
| [fastnbt](https://github.com/owengage/fastnbt) | MIT | NBT read/write throughout the compiler and generators |
| [misode/mcmeta](https://github.com/misode/mcmeta) | **No license declared** — used as a MIRROR only, nothing of its own authorship taken | Where this repo's pinned 1.21.11 game data is fetched from: the Brigadier command tree, the item/entity/sound registries, and — added by the PR that records this row — the **block-state registry** `crates/dsl/data/blocks-1.21.11.json` (1166 blocks, every property and legal value), which `delvewright_dsl::blocks` and `gallery/prefab-generator/src/prefab_invariants/invariants.rs` check every emitted block against. Checked 2026-08-11: the repository has **no `LICENSE` file and no license metadata on any branch**, so under this project's own rule (unlicensed source = ideas only) nothing authored by it may be taken — and nothing is. What is vendored is Mojang's own `--reports` generator output, republished verbatim; mcmeta contributes the mirroring, not the content, and the content is a factual description of the pinned game version this project already targets (ADR-0009). The transform applied on top (namespacing, sorting, and splitting each source entry's legal values and its default state into the two tables that answer the two questions) is this repo's, in `tools/maintenance/extract-*.py`, each pinning its source SHA-256. The alternative route — running Mojang's data generator locally — needs a JDK the build host did not have, and is recorded in `crates/delvec/data/PROVENANCE.md` as the route to take if this mirror ever disagrees with it. Earlier vendored files predate this ledger's coverage of the data layer and are covered by this row for completeness rather than newly adopted |
| [clap](https://github.com/clap-rs/clap) | MIT/Apache-2.0 | Argument parsing for every binary this repo ships or runs — `delvec`, `delvec schem`, `delvec prefab`, `delvec render`, and `delvec grammar` (added by the PR that records this row). Predates this ledger's coverage of the CLI layer; recorded now rather than left implicit |
| [mineflayer](https://github.com/PrismarineJS/mineflayer) (+ mineflayer-pathfinder) | MIT | The bot that plays every delve before humans do (`harness/`) |
| [PackTest](https://github.com/misode/packtest) | MIT | Datapack mechanism assertions (validation only, never ships) |
| [Fabric Loader](https://github.com/FabricMC/fabric-loader) (+ [Fabric Installer](https://github.com/FabricMC/fabric-installer)) · [Fabric API](https://github.com/FabricMC/fabric-api) | Apache-2.0 · Apache-2.0 · Apache-2.0 | The mod loader and the API mod PackTest needs, baked into the validation toolserver image at the versions `versions.toml [fabric]` records (`validation/Dockerfile.toolserver`; ADR-0003 tooling only, never on the player-facing server). Licences verified from each repository's `LICENSE` through the GitHub licence API (SPDX `Apache-2.0` for all three); Apache-2.0 is one-way compatible into GPL-3.0-or-later. Not vendored, not ported; nothing from them enters a shipped delve |
| [itzg/docker-minecraft-server](https://github.com/itzg/docker-minecraft-server) | Apache-2.0 | Server container base for validation and shipped delves |
| [beet](https://github.com/mcbeet/beet) / [mecha](https://github.com/mcbeet/mecha) | MIT | Independent CI cross-check of emitted mcfunction (ADR-0011) |
| [cargo-nextest](https://github.com/nextest-rs/nextest) | Apache-2.0 OR MIT | The runner of the Rust suite in the `rust` CI job (spec-0126 §1.1): one process per test and a JUnit report of per-test times. Installed by `cargo install --locked` at the exact version `versions.toml [ci] nextest_version` records. Licence verified from the crates.io metadata of `cargo-nextest` 0.9.148 (`license = "Apache-2.0 OR MIT"`). A CI tool only: nothing from it enters a shipped delve or a published crate |
| [cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov) | Apache-2.0 OR MIT | Region coverage of the Rust suite's one CI run, judged by `tools/ci/coverage-floor.py`, and the instrument of the per-test map `tools/ci/test-coverage-map.sh` (spec-0126 §1.2, §3.1). Installed at the exact version `versions.toml [ci] llvm_cov_version` records. Licence verified from the crates.io metadata of `cargo-llvm-cov` 0.9.1 (`license = "Apache-2.0 OR MIT"`). A CI and measurement tool only |
| [cargo-mutants](https://github.com/sourcefrog/cargo-mutants) | MIT | Mutation testing, the second instrument a test removal is proven by (`tools/ci/test-kill-set.sh`, spec-0126 §3.3). Installed by whoever runs the proof at the exact version `versions.toml [ci] mutants_version` records. Licence verified from the crates.io metadata of `cargo-mutants` 27.1.0 (`license = "MIT"`). A measurement tool only; not run in CI |
| [zip](https://github.com/zip-rs/zip2) | MIT | Reading the pinned client jar / resource-pack archive by name for the viewer's derived block-colour table (`crates/delvec/src/compiler/view/assets.rs`). A direct dependency of the published `delvec` since the CPU render surface moved into it (ADR-0021 §1); it is a direct one because the derivation needs `data/**/worldgen/biome/*.json` for grass, foliage and water tint, which Nucleation's resource-pack loader does not expose. Licence verified 2026-08-11 from the upstream `LICENSE` file ("MIT License", Copyright (c) 2014 Mathijs van de Nes) and the crates.io metadata for `zip` 2.4.2 (`license = "MIT"`). Not vendored, not ported |
| [image](https://github.com/image-rs/image) | MIT/Apache-2.0 | PNG decode and composite for the CPU render arms the published `delvec` carries (ADR-0021 §1): block textures out of the client jar for the derived colour table, and the contact sheet's tiled, labelled cells. Also the decoder spec-0084 needs: a `world.textures[]` image is decoded to prove it is a PNG and to read its size (`DW0940`), and `delvec textures` decodes it and vanilla's to draw the comparison sheet — no second decoder was adopted. Default features are off — the surface reads and writes PNG only, and the rest of the crate's decoders would be shipped for nothing. Not vendored, not ported |
| [crc32fast](https://github.com/srijs/rust-crc32fast) | MIT/Apache-2.0 | CRC-32 for the deterministic NPC-skin resource-pack zip (spec-0009) |
| [linkme](https://github.com/dtolnay/linkme) | MIT/Apache-2.0 | The DW-code registry: every `dw_code!` declaration registers itself into one link-time distributed slice, which `delvec codes` prints, so the list of codes a binary declares is the declarations themselves with no second list. Licence verified from `linkme` 0.3.37, the version this workspace locks: `Cargo.toml` `license = "MIT OR Apache-2.0"`, with `LICENSE-MIT` and `LICENSE-APACHE` in the package. Not vendored, not ported |
| [schemars](https://github.com/GREsau/schemars) | MIT | Derives every JSON Schema this engine exports from the Rust type it describes, so the authoring aid a campaign author reads and the type the compiler parses cannot be two different forms. Long a dependency of `delvewright-dsl` (every stage schema); also a direct dependency of the **published** `delvec` crate, which derives the schemas of the documents a creator's tools write that are not stage documents — the showcase camera record and a `delvec sculpt` form — since they have no `Stage` to reach `dsl::schema` through. Licence verified from the upstream `LICENSE` file of `schemars` 1.2.2, the version this workspace locks ("MIT License", Copyright (c) 2019 Graham Esau), cross-checked against that crate's own `Cargo.toml` (`license = "MIT"`). Not vendored, not ported |
| [ron](https://github.com/ron-rs/ron) | MIT/Apache-2.0 | The store of proofs (spec-0151 §10.9) keeps each value a check kept for a later check in RON, and a later build reads it back typed when a check that runs asks for it: a self-describing format, so every shape serde's derive writes — an untagged enum, a skipped default, a map keyed by a cell — reads back as itself. Already in the dependency graph at the same version through Nucleation. Licence verified from `ron` 0.8.1, the version this workspace locks: `Cargo.toml` `license = "MIT OR Apache-2.0"`, with `LICENSE-MIT` and `LICENSE-APACHE` in the package. Not vendored, not ported |
| [sha2](https://github.com/RustCrypto/hashes) (RustCrypto) | MIT/Apache-2.0 | SHA-256 for content-addressed provenance: datapack hashing in `delvec`, and the grammar program hash a generated prefab's metadata carries (spec-0027) |
| [blake3](https://github.com/BLAKE3-team/BLAKE3) | CC0-1.0 OR Apache-2.0 | A non-optional dependency of Nucleation, named directly in `crates/delvec/Cargo.toml` for exactly one reason: to turn on its `pure` feature, which drops the C and assembly implementations so `cargo check --target` for a shelf target needs no C cross-compiler. Nothing of ours calls it. Licence verified from the crate's own manifest (`license = "CC0-1.0 OR Apache-2.0 OR Apache-2.0 WITH LLVM-exception"`, blake3 1.8.7, the version this workspace locks); both arms are in the ADR-0013 allowlist. Not vendored, not ported |
| [actions/upload-artifact](https://github.com/actions/upload-artifact) + [actions/download-artifact](https://github.com/actions/download-artifact) | MIT | Carrying each release-shelf archive from its own build runner to the job that publishes it (`.github/workflows/engine-release.yml`, ADR-0017). SPDX ids verified 2026-08-06 via the GitHub API against both repositories. First CI actions recorded here; the pre-existing `actions/checkout` (MIT) and `Swatinem/rust-cache` (LGPL-3.0) predate this ledger's coverage of the CI layer and are noted for completeness rather than newly adopted. Nothing from any of them enters a shipped delve or a published crate — they run only on the runner |
| [open_clip](https://github.com/mlfoundations/open_clip) (`open_clip_torch`) | MIT | Image↔image similarity for the contact-sheet **ranking** (`tools/creator/refscore.py --backend open-clip`, spec-0028 §3): CLIP embeddings of the reference image and of each candidate render, compared by cosine. License verified 2026-08-09 from the upstream `LICENSE` file ("MIT License", Ilharco/Wortsman/Carlini et al.) and cross-checked against the PyPI metadata for `open-clip-torch` 3.3.0 (`license = "MIT"`, OSI MIT classifier). **Optional and NOT in CI**: it and its PyTorch dependency are multi-GB, so nothing in this repo installs them — they live in a creator's own virtualenv, and CI exercises the loop with the dependency-free `stub` backend. Not linked, not vendored, not ported: an out-of-process Python import at generation time only. Nothing from it enters a shipped delve, and the numbers it produces order a working page that is never committed |
| [t2v_metrics](https://github.com/linzhiqiu/t2v_metrics) (VQAScore) | Apache-2.0 | Text↔image alignment scoring for the same ranking (`tools/creator/refscore.py --backend vqascore`): a VLM is asked how well a candidate render answers the reference prompt. License verified 2026-08-09 from the upstream `LICENSE` file (Apache License 2.0, verbatim) and cross-checked against the PyPI metadata for `t2v-metrics` 3.0 (OSI "Apache Software License" classifier). Apache-2.0 is one-way compatible into GPL-3.0-or-later, which is all this needs — like `open_clip` it is **optional, absent from CI, out-of-process, and never linked, vendored or ported**. Note that the *model checkpoints* it downloads (CLIP-FlanT5 and friends) carry their own separate terms: they are fetched by the creator into a local cache, are never redistributed by this project, and their only output is a number ordering a gitignored working page — no model output reaches a shipped asset (ADR-0013) |
| [skinpy-extended](https://github.com/Bonenk/skinpy-extended) | MIT | Part/face-addressable 64×64 skin composition **and** the deterministic isometric player-model preview renderer (`tools/creator/skin`, spec-0009). Pinned `==1.0.1`. License declared in the project's `pyproject.toml` (`license = {text = "MIT"}` + the OSI MIT classifier); it is a fork of the MIT [t-mart/skinpy](https://github.com/t-mart/skinpy). Note: no standalone `LICENSE` file ships in the repo/sdist as of 2026-07-31 — the metadata declaration is the evidence of record. |
| [NumPy](https://github.com/numpy/numpy) | BSD-3-Clause AND 0BSD AND MIT AND Zlib AND CC0-1.0 | A runtime dependency of skinpy-extended, pinned `==2.4.6` in `tools/creator/skin` because the composer's seeded `Generator` decides pixels. License verified from the installed 2.4.6 wheel's `License-Expression` metadata; every term is permissive and GPL-3.0-compatible. Not vendored |
| [Pillow](https://github.com/python-pillow/Pillow) | MIT-CMU | A runtime dependency of skinpy-extended, pinned `==12.3.0` in `tools/creator/skin`: it carries the composed image and renders previews, and does not encode the committed skin PNG. License verified from the installed 12.3.0 wheel's `License-Expression` metadata (MIT-CMU, the HPND-family permissive licence, GPL-3.0-compatible). Not vendored |

Plus ordinary Rust/TypeScript dependencies as declared in `Cargo.lock` /
`package-lock.json` under their respective licenses.

## Ported algorithms (prefab generation)

Ideas only: the algorithmic *techniques* are re-implemented in our own Rust from
their published description. No third-party source files are read or copied —
algorithms are not copyrightable, only their concrete expression.

### Implemented — cave/shore tileset (the cave generator, kept in the content repository as `prefabs/generators/cave-generator`; its palette family is ported into `delvec`'s edit stage)

| Source | License (verified) | Technique we re-implemented |
|---|---|---|
| [SpecificProtagonist/frightful_hobgoblin](https://github.com/SpecificProtagonist/frightful_hobgoblin) (GDMC 2024 winner) | Gay Agenda License 1.0 — MIT-derived permissive¹ | (A1) value-noise-weighted block palettes with edge-distance / height **weathering bias**; (A5) silhouette / edge **roughening** (eroded roofline crown, corner chamfer, outer-face divots); ceiling **vaulting** (A4, dome-lite) |
| Cellular-automata cave shaping (4-5 rule) — RogueBasin / Kun / gridbugs | classic published technique | (A8) 4-5-rule CA perturbing the inner wall face into organic alcoves/bumps, replacing straight-walled interiors |

¹ **License check (verified 2026-07-31 against the upstream `LICENSE`).** The "Gay
Agenda License 1.0" grants the full MIT set (use/copy/modify/merge/publish/
distribute/sublicense/sell); it has no copyleft, no non-commercial, and no
no-derivatives clause. It *adds* two conditions on the licensee's **conduct**
(actively support LGBTQ+ rights; vocalise a set phrase at least once during use)
plus a termination clause. Because those behavioural obligations are plausibly
"further restrictions" under **GPL-3.0 §7**, combining the upstream *code* verbatim
into this GPL-3.0-or-later repository is legally ambiguous. We therefore treat the
work as **ideas-only** and re-implement the algorithms from their description at a
distance — which sidesteps §7 entirely, since techniques are uncopyrightable. No
upstream code was ingested. Attribution recorded here and in each prefab's metadata.

### Evaluated, not implemented

| Source | License | Technique |
|---|---|---|
| [Niels-NTG GDMC 2024](https://github.com/Niels-NTG/gdmc2024) · [mxgmn/WaveFunctionCollapse](https://github.com/mxgmn/WaveFunctionCollapse) | MIT | Wave-function-collapse tiling over prefab modules (rotation/adjacency, single-threaded deterministic path only) for seamless interior/facade tiling |

## Ported source — Box-Split Grammars (`crates/delvec/src/grammar`, spec-0027)

Unlike the section above, this is a **source port**, not a re-derivation: the
upstream Python was read, and `crates/delvec/src/grammar` is a Rust translation of its
grammar core. The licence permits exactly that, so nothing is gained by keeping
a distance from it.

| Source | License (verified) | What we ported |
|---|---|---|
| [yawgmoth/GDMC25](https://github.com/yawgmoth/GDMC25) (Slothlab, GDMC 2025) | BSD-3-Clause | The Box-Split Grammar core of `SplitGrammar.py` / `GrammarBox.py` — box representation, the `split` size algebra, reorientation, constraint evaluation and the rule interpreter — plus its three example grammars (`MakeTemple.py` / `Tetrastyle.py`, `MakeCastle.py`, `MakeChurch.py`) as `crates/delvec/src/grammar`'s rule library. Not ported: the settlement pipeline around it (buildsite location, road grids, houses, parks) and the Amulet world-writing layer, neither of which this project needs. |

**Licence check (verified 2026-08-04 by reading `LICENSE.txt` in a fresh clone
at commit `fa993b9`, not the GitHub licence API).** The file is the unmodified
3-clause BSD text, `Copyright 2025, Slothlab`: redistribution in source form is
permitted provided the copyright notice, the conditions and the disclaimer are
retained, and the copyright holder's name may not be used to endorse derived
products. BSD-3-Clause is GPL-3.0-compatible, so the port may live in this
GPL-3.0 repository. The retention obligation is met by
[`crates/delvec/LICENSE-GDMC25`](../crates/delvec/LICENSE-GDMC25), a verbatim
copy of the upstream licence, plus a provenance note in every ported module. We
do not claim or imply endorsement by Slothlab or its contributors.

The algorithm the port implements is published: **Markus Eger, *Box-Split
Grammars*, FDG '22** ([DOI 10.1145/3555858.3555865](https://doi.org/10.1145/3555858.3555865)) —
cited both as prior art and as the specification the port is judged against.
Upstream credits the framework to Eger with contributions by Nicholas Baron and
an Amulet port by Kevin Kwik and Antoine Si; the temple and castle grammars are
Eger's, the church grammar is Janista Gitbumrungsin's.

**Where the port differs from upstream, so the row above is not read as a claim
about the current code.** Upstream's orientation is an unsigned axis
permutation. Ours carries a sign per local axis — the 48 signed axis maps rather
than the 6 permutations — so a piece can be turned *round* as well as turned 90°
(`crates/delvec/src/grammar/geom.rs`). That is original work, not a port: nothing
upstream has it, and it is not part of the FDG '22 formulation.

## Evaluated, not adopted (NPC skin pipeline, spec-0009)

| Project | License | Disposition |
|---|---|---|
| [skinview3d](https://github.com/bs-community/skinview3d) | MIT | **Not adopted.** spec-0009 anticipated a "skinview3d-lineage, Node" preview renderer, but skinview3d is browser-only (three.js/WebGL); a headless build needs a fragile native-GL stack whose output varies across GPU drivers — contradicting the "produced deterministically" acceptance criterion. `skinpy-extended`'s pure-Python isometric renderer serves the verify loop deterministically, so no WebGL dependency was added. |

## Consulted, ideas only (the face at 8x8)

Where the features of a human face go on an 8×8 Minecraft head front is settled
in [`docs/reference/face-craft.md`](reference/face-craft.md) against established
practice. **Nothing here is adopted, ported, vendored or copied** — these are
prose tutorials read for their rules, and rules about where a mouth goes are not
copyrightable. No image, asset or source file from any of them is in this
repository.

| Source | What we took |
|---|---|
| [BlockSkinLab, *How to Add Eyes, a Mouth, and a Face to a Minecraft Skin*](https://www.blockskinlab.com/blog/how-to-add-eyes-to-minecraft-skin/) | Eyes on one row in the upper-middle with a forehead row kept above them; the mouth one or two rows below the eyes; two adjacent dark pixels merging into a visor or nose |
| [PlanetMinecraft, *The Science of Skinning: Head and Face Design*](https://www.planetminecraft.com/blog/the-science-of-skinning-head-and-face-design/) | The top rows of the grid are masked by hair; light comes from above and one side; very light corner shading reads wrong in play |
| [DinowCookie, *Human anatomy: tips and tricks for shading human skins*](https://www.planetminecraft.com/blog/dinow-s-tutorials-part-5-human-anatomy-tips-and-tricks-for-shading-humans-skins/) | A 1×2 mouth in a dark shade; darkening around the chin to round the head; shading under the hairline where there is a fringe |
| [Envato Tuts+, *How to Create a Minecraft Skin in Adobe Illustrator*](https://design.tutsplus.com/tutorials/how-to-create-a-minecraft-skin-in-adobe-illustrator--cms-30831) | The mouth as a 2×1 rectangle, centred, one pixel from the bottom edge of the face |
| [Saint11 (Pedro Medeiros), *Basic Shading*](https://saint11.art/pixel_art_articles/article4/) | Pillow shading — darkening an outline uniformly instead of lighting from a direction — as the trap to avoid when tapering a jaw |

**The vanilla default player skins are Mojang's assets and are not adopted
either.** `docs/reference/face-craft.md` records counts measured over them — which
row holds the eyes, how wide the mouth is, how dark a chin corner is relative to
the cheek beside it. Those are facts about the game. No hex value from them
appears in any file in this repository, and no default skin is redistributed.

## Block palette selection (spec-0035)

The palette layer's measurement is this repo's own, over its own pinned data.
One published transform is used, and the closest prior art is surveyed here with
its verdict, because "we looked and took nothing" is a different ledger status
from "we took nothing because we did not look".

### Adopted — a published transform

| Source | License (verified) | What we use |
|---|---|---|
| [Oklab](https://bottosson.github.io/posts/oklab/) — Björn Ottosson, 23 Dec 2020 | **Public domain**, with MIT offered as an alternative: "The code is available in public domain, feel free to use it any way you please. It is also available under an MIT licensee if you for some reason can't or don't want to use public domain software." (verified 2026-08-13 from the post itself) | The sRGB → Oklab transform in `tools/creator/block-appearance.py`, written from the published LMS matrices and cube-root pipeline. It is the whole reason a block's "how coloured is it" is ONE number comparable across every block the appearance table measures: Oklab's lightness axis is perceptually uniform and its chroma is a plain Euclidean radius in (a, b), which sRGB and HSL do not give. No implementation is reproduced — the constants are the published ones and the surrounding code is ours. |

### Surveyed, nothing ported — and why

| Source | License (verified) | Disposition |
|---|---|---|
| [Blockpedia](https://github.com/Nano112/blockpedia) (Rust, crates.io `blockpedia` 0.1.9) | **MIT** — "Copyright (c) 2024 Harrison Nano112", verified 2026-08-13 from the upstream `LICENSE` file and cross-checked against `Cargo.toml` (`license = "MIT"`); the two agree | **Ideas-only, and the reason is the source rather than the licence.** MIT would have permitted a port outright. spec-0035 §2 names it as the closest real prior art on the strength of its advertised k-means and edge-weighted colour extraction, block families and shape variants; reading the implementation, none of those three is what the name says. `extract_clustered_color(&self, img, _k)` ignores `k` and returns a plain arithmetic mean over pixels with alpha > 128 — its own comment reads "Simple k-means (just return average for now, can be improved)". `extract_edge_weighted_color` applies no edge operator at all: it crops a border margin of `(width.min(height) / 8).max(1)` and averages the centre. And `rgb_to_oklab_simple` is not Oklab — it is a Rec.709 luma plus two hand-rolled opponent terms, so its `oklab_distance` and `GradientMethod::LinearOklab` measure something else under Oklab's name. Families and shape variants are ID-suffix morphology (`get_block_families`, `detect_block_family`, `extract_block_shape`), which is precisely the derivation spec-0035 §3.4 rules out — `packed_mud`/`mud_bricks` and `end_stone`/`stone` mis-merge in opposite directions under stem matching. Its data is also 1.20.4, where this project is pinned to 1.21.11 (ADR-0009). So: our extraction is the real Ottosson transform over the pinned jar's own pixels, families come from vanilla's recipe graph and forms from vanilla's own tags. The one idea genuinely taken is architectural and was already spec-0035 §4.1's — precompute a per-block derived colour table once and cache it (Blockpedia's `data/color_cache.json`) — which is a shape, not code. Recorded so no future session re-does this reading. |
| [mc_block_color_mapper](https://github.com/RandomGamingDev/mc_block_color_mapper) | MIT | **Ideas-only.** Cited in spec-0035 §2 as precedent that a derived per-block colour table is publishable. Nothing taken; our numbers are measured from the pinned 1.21.11 jar. |
| [MCPalette](https://github.com/LordKnish/MCPalette) | **No licence declared** | **Ideas-only by rule** (ADR-0013: an unlicensed source is never ported), and in fact no idea from it is used either. |
| mctoolbox · BlockBlend · Palettinator · deltacalculator · [blockpalettes.com](https://www.blockpalettes.com/) · minecraft-pixel-art.com/collections | Site ToS, no data licence disclosed | **Nothing taken, including taxonomies.** minecraft-pixel-art's 15 overlapping collections are the only faceted prior art found, and the taxonomy is not obtainable under a licence — our facets are computed from vanilla data instead. |
| [Ashby material-selection charts](https://www.sciencedirect.com/topics/materials-science/material-selection-chart) · CMF (colour–material–finish) practice | Published method | **Cited as method, not ported.** The screen → shortlist → **look** shape is theirs: turn an impossible decision space into a small one by eliminating on computed properties, then let the eye finish. CMF is where the leaf is named explicitly — a shortlist ends at samples, never at a number, which is why `--sheet` exists. |
| Builder-community craft rules (60/30/10; "share two of three: colour temperature, brightness, material logic") | Unattributable folk practice | Cited, not ported. spec-0027 §4 already adopts 60/30/10; spec-0035 supplies the measurement that makes "loud" computable. |

**No texture is redistributed.** The jar is read from the creator's own
installation (the Lumenwright row's rule), the swatch sheet is generation-time working
material in a gitignored directory, and nothing it touches can move a delve's
bytes (ADR-0006) or carry a licence into one (ADR-0013).

## Writing craft & translation (generation-time prompts)

Prose is authored by an LLM at generation time, so the craft rules live in the
`/new-delve` skill and in `tools/creator/i18n-translate.py`'s prompts rather than in
compiled code. Licences below re-verified from the primary source on 2026-08-03.

| Source | License (verified) | What we took |
|---|---|---|
| [andrewyng/translation-agent](https://github.com/andrewyng/translation-agent) | MIT — "Copyright (c) 2024 Andrew Ng" (repo `LICENSE`) | The three-step **translate → reflect → improve** shape and the four critique axes (accuracy / fluency / style / terminology) behind `--reflect` in `tools/creator/i18n-translate.py`. Our prompts extend them with domain criteria (NPC persona, key-kind conventions, render width), a re-derived translationese checklist in place of the generic "fluency" criterion, and an explicit anti-churn rule. |
| Strunk, *The Elements of Style* (1918) — [Gutenberg ebook 37134](https://www.gutenberg.org/ebooks/37134) | Public domain ("Public domain in the USA."; first published 1918) | Rules 12 and 13 and Rule 13's substitution table, quoted in the skill's plain-prose baseline. **Only the 1918 Strunk is quotable** — the rules most people attribute to it ("omit needless words" aside) come from E. B. White's 1959 chapter and are still in copyright; those are ideas-only. |
| Wikipedia, *[Signs of AI writing](https://en.wikipedia.org/wiki/Wikipedia:Signs_of_AI_writing)* | CC BY-SA 4.0 | **Ideas only, by choice — not by licence.** Its taxonomy (negative parallelisms, rule of three, participial stacking) informed the section-A checklist, which is written from scratch. Importing the text verbatim *is* available to us: Creative Commons' 2015 compatibility declaration makes CC BY-SA 4.0 **one-way compatible with GPLv3**, so an adaptation may be relicensed GPLv3. We did not, because that page is written for Wikipedia editors — it spends most of its length on citation defects, markup artifacts and promotional tone, none of which apply to NPC dialogue — so re-deriving for fiction was simply the better text. If a future PR does want a list verbatim, the route is open: relicense the adaptation as GPLv3 and carry a provenance note naming the article, its revision and the compatibility declaration. |

Ideas-only inspiration, **no text ported** — listed because each shaped a
decision, not because anything was taken. Most are unlicensed or copyrighted, so
ideas are all that is available; where a licence *would* have permitted more, the
entry says so, because a ledger that records a business decision as a legal
prohibition is a wrong record.

- `NemoVonNirgend/NemoEngine`'s anti-slop interview notes — **no LICENSE file**.
  The framing "pattern warnings, not technique bans" and the fiction-specific
  tells (observation+verdict dialogue glosses, standalone simile fragments,
  stock intensity moves, purposeless gesture) were re-derived in our own words
  for the skill. Nothing is quoted.
- `EQ-bench/creative-writing-bench` — repository metadata declares
  `license: null`; its rubric text is therefore unusable and was not used.
- `immersive-translate/prompts` and the circulating 信达雅 prompt lineage — no
  license. Two *techniques* were adopted, both uncopyrightable in themselves:
  materialising the critique before fixing it, and an anti-churn threshold.
- 余光中《论中文的常态与变态》 and 思果《翻译研究》 — copyrighted. The 翻译腔
  checklist in the i18n prompts is our own paraphrase of the tradition they
  established, not a reproduction of either text.
- `yetone/openai-translator` — AGPL-3.0. **Not adopted as a cost/benefit call,
  not a legal bar**: AGPLv3 and GPLv3 combine explicitly (each licence's §13
  provides for it), so we *could* have taken code. Nothing beyond prompt ideas
  was needed, and taking on the network-interaction copyleft for a few prompt
  lines is a bad trade. (Separately, the widely repeated claim that it is the
  origin of the 信达雅 prompt does not survive checking its source.)

## Research that shaped the design (cited; no code ported)

- GDMC AI Settlement Generation Challenge — [arXiv:1803.09853](https://arxiv.org/abs/1803.09853) and eight years of competition results.
- LL3M: Large Language 3D Modelers — [arXiv:2508.08228](https://arxiv.org/abs/2508.08228) (agentic code-authoring + visual self-critique loops).
- SpatialGrammar — [arXiv:2604.27555](https://arxiv.org/abs/2604.27555) (DSL-driven 3D scenes with render-feedback refinement).
- BLOCK character-to-skin generation — [arXiv:2603.03964](https://arxiv.org/abs/2603.03964) (CC BY 4.0).
- StoryScope: Investigating idiosyncrasies in AI fiction — [arXiv:2604.03136](https://arxiv.org/abs/2604.03136) (Russell, Rajendhran, Pham, Iyyer, Wieting). Human-vs-AI separation at 93.2% macro-F1 from **narrative structure alone**, robust to style editing, with per-model fingerprints. It is the evidence behind the `/new-delve` skill's convergence section: the tell is a shared narrative posture, not a vocabulary, and Claude's measured signature is the flattest event escalation of the models tested. Cited only — no code or text used.
- Game-writing reference (`docs/reference/game-writing.md`, `game-writing-evidence.md`) — cited only, short quotations for criticism, no code or text ported: Mangiron & O'Hagan, *Game Localisation: Unleashing Imagination with "Restricted" Translation* (JoSTrans 6, 2006); Xiao, *How different is translated Chinese from native Chinese?* (IJCL 15:1, 2010); Li et al., *Lost in Literalism* ([arXiv:2503.04369](https://arxiv.org/abs/2503.04369)); Guo et al., *Do Large Language Models Have an English Accent?* ([arXiv:2410.15956](https://arxiv.org/abs/2410.15956)); Guo et al., HC3 ([arXiv:2301.07597](https://arxiv.org/abs/2301.07597)); Wein & Schneider, *Lost in Translationese?* ([arXiv:2304.11501](https://arxiv.org/abs/2304.11501)); Kuwanto et al., *The Storyboard Approach* ([arXiv:2407.10152](https://arxiv.org/abs/2407.10152)); Paech et al., *Antislop* ([arXiv:2510.15061](https://arxiv.org/abs/2510.15061)); Reinhart et al., *Do LLMs write like humans?* (PNAS 122:8, 2025); Haviland & Clark, *What's new?* (JVLVB 13:5, 1974); Callison-Burch et al., *(Meta-) Evaluation of Machine Translation* (WMT 2007); Microsoft Writing Style Guide; Nielsen Norman Group, *Error-Message Guidelines*; Game Accessibility Guidelines; Slabinski, *8 Key Principles of Writing Effective Game Dialogue* (Game Developer); FromSoftware item descriptions as transcribed by the Fextralife wikis (quoted for analysis). 余光中 and 思果 remain ideas only, as above.
- Container and readability practice (`docs/reference/game-writing.md` L3) — ideas only, nothing quoted beyond a one-line question or ported: bg3.wiki, *[Container](https://bg3.wiki/wiki/Container)* (the site footer: "Content is available under CC BY-NC-SA 4.0 or CC BY-SA 4.0"; only a count is taken, a fact, and no text, so the NC arm binds nothing); Brendon Chung, *[Level Design: Readability](https://blendogames.com/news/post/2026-06-xx-leveldesign_readability/)* (blendogames.com, no licence stated, so ideas only under ADR-0013), which is also where the *Skin Deep* team's standardised climb, fit-through and exit metrics are shown (Blendo Games; the metrics appear only as images in that post, and none is reproduced).
- Game-audio reference (`docs/reference/game-audio.md`) — cited only, paraphrased, nothing quoted or ported: David Canela, *[The Sound of Dark Souls](https://www.gamedeveloper.com/audio/the-sound-of-dark-souls)* (Game Developer community blog; the page states "Copyright © … Informa", no open licence, so ideas only); Freitas, *From epic fail to epic music* (JoSSIT 3, 2020); Collins, *Game Sound* (MIT Press, 2008); Sweet, *Writing Interactive Music for Video Games* (Addison-Wesley, 2014); Audiokinetic's Wwise documentation. All rights reserved unless stated; ideas only.
- Web-narrative reference (`docs/reference/web-narrative.md`) — cited only, paraphrased, nothing quoted or ported: Ashwell, *Standard Patterns in Choice-Based Games*; Short, *Beyond Branching*; Fabulich, *By the Numbers* (Choice of Games); GDC session descriptions (Beachum; Ingold); Lynch, *The Image of the City*, via Totten, *An Architectural Approach to Level Design*; trade-press and wiki coverage of *The Witcher 3*, *Dishonored* (Fandom, CC BY-SA), *Fallout: New Vegas*, *Mass Effect 3*, Telltale, *Deus Ex* and *Half-Life 2*. All rights reserved unless stated; ideas only.
- Body-movement reference (`docs/reference/body-movement.md`, spec-0113) — the pinned 1.21.11 jars read by mapped name under the Minecraft EULA for the engine's own simulator; no game code, mapping or asset is reproduced. Cross-checked against [prismarine-physics](https://github.com/PrismarineJS/prismarine-physics) 1.11.1 (MIT, the harness's own dependency, run as an independent instrument; nothing ported). Prior art read for ideas only, nothing ported: [Baritone](https://github.com/cabaletta/baritone) `MovementParkour` (LGPL-3.0) — a parkour edge is proven per launch cell and sprint state, with ascents bounded shorter than flat jumps; mineflayer-pathfinder 2.4.5 `getMoveParkourForward` (MIT) — the table of forward, up and down parkour moves the harness bot can drive, which spec-0113 §6 holds a declared jump to; the Minecraft Parkour Wiki (Fandom, CC BY-SA) — jump-distance vocabulary used only as a cross-check of the engine's own simulation, never as its source.
- Script-review reference (`docs/reference/script-review.md`) — cited only, paraphrased, one sentence quoted for criticism, nothing ported: Catmull with Wallace, *Creativity, Inc.* (Random House, 2014; copyrighted; the "good notes" passage as excerpted in the author's blog and First Round Review); Lerman and Borstel, *Critical Response Process* (lizlerman.com; copyrighted; the four step names paraphrased); Nielsen, *Severity Ratings for Usability Problems* (Nielsen Norman Group, 1994; copyrighted; the scale paraphrased); Desurvire, Caplan and Toth, *Using Heuristics to Evaluate the Playability of Games* (CHI 2004 Extended Abstracts; ACM; heuristics paraphrased); Van Dine, *Twenty Rules for Writing Detective Stories* (The American Magazine, 1928; public domain in the United States); Meier, *Interesting Decisions* (GDC 2012) as reported by Game Developer (copyrighted; ideas only); MCV/Develop's interview with Tomaszkiewicz and Sasko on fetch quests (copyrighted; ideas only); Koster, *A Theory of Fun for Game Design* (O'Reilly; copyrighted; ideas only); Ryan, Rigby and Przybylski, *The Motivational Pull of Video Games* (Motivation and Emotion 30:4, 2006; Springer; ideas only); TES Renewal: Skywind, *Quest Design Principles* (no licence stated; ideas only); trade guides to script coverage (glcoverage.com, Filmustage, writing-world.com) and table reads (Celtx, Casting Networks) (copyrighted; ideas only).
- Place-craft reference (`docs/reference/place-craft.md`, spec-0123) — cited only, paraphrased, nothing quoted beyond a phrase or ported: WesterosCraft, *Building fundamentals: Interiors* and *Exteriors* (no licence stated; ideas only); Minecraft Wiki, *Tutorial: Settlement guide* and *Tutorial: Adding beauty to constructions* (CC BY-NC-SA 3.0; ideas only); Worch and Smith, *What Happened Here? Environmental Storytelling* (GDC), as relayed by Nieman Storyboard (all rights reserved; ideas only); Wikipedia, *Signage* (CC BY-SA 4.0); ADA Standards chapter 3 (US federal publication); International Building Code 2021 §1003.5 and §1011.6 (copyrighted, paraphrased).
- Route-novelty research (`docs/reference/place-craft.md` §11) — cited only, paraphrased, one developer sentence quoted for criticism, nothing ported: Bartosz von Ochman (CD Projekt RED) in Noclip's *Designing The World of The Witcher 3*, as quoted in Jaber and Cojanu, *[The 40 Seconds Rule and Points of Interest in The Witcher 3: Wild Hunt](https://uu.diva-portal.org/smash/get/diva2:1569059/FULLTEXT01.pdf)* (Uppsala University thesis; copyright the authors, its measurements taken as facts); Nintendo Life relaying a CD Projekt RED anniversary stream (copyrighted; ideas only); Nintendo's CEDEC 2017 *Breath of the Wild* field-design talk as relayed by Game Maker's Toolkit and by a summary of Matt Walker's translation (copyrighted; ideas only); Fujibayashi on the Kyoto overlay (The Verge) as relayed by GoNintendo (copyrighted; ideas only); Rogers, *Everything I Learned About Level Design I Learned from Disneyland* (GDC 2009) via Doctorow's notes (no licence stated; ideas only); Booth, *Replayable Cooperative Game Design: Left 4 Dead* (Valve, GDC 2009 slides; copyrighted, paraphrased); Wikipedia, *Half-Life 2: Lost Coast* (CC BY-SA 4.0); Luban, *Open World Level Design: The Full Vision* part 2, and Pugh, *Level design tips and tricks* (Game Developer; copyrighted, ideas only); Minecraft Wiki, *Sprinting* (CC BY-NC-SA 3.0; ideas only, the speeds are facts).
- Terrain-grade reference (`docs/reference/terrain-grade.md`) — cited only, short quotations, nothing ported: the pinned game's `Beardifier` and `TerrainAdjustment`, read from the bytecode for what the game does and re-implemented in nothing (the engine's grade is its own integer rule); Microsoft Learn, *Jigsaw Structures Documentation* (the `terrain_adaptation` table); the WorldEdit documentation, *Region Operations* (no licence shown; ideas only); Salge and others, *Impressions of the GDMC AI Settlement Generation Challenge in Minecraft* — [arXiv:2108.02955](https://arxiv.org/abs/2108.02955) (the judges' comments on terrain), beside the competition paper above.
- Order reduction in `DW0485`'s every-order search (`docs/reference/order-reduction.md`) — cited, the method implemented from the published descriptions, no code ported: Valmari, *Stubborn sets for reduced state space generation* (Advances in Petri Nets 1990, LNCS 483); Godefroid, *Partial-Order Methods for the Verification of Concurrent Systems* (LNCS 1032, Springer 1996); Peled, *All from one, one for all: on model checking using representatives* (CAV 1993); Clarke, Grumberg and Peled, *Model Checking* (MIT Press 1999); Godefroid, Holzmann and Pirottin, *State-space caching revisited* (Formal Methods in System Design 7, 1995). All rights reserved; ideas only.
- Keyed proofs (`docs/reference/keyed-proofs.md`, spec-0151) — cited, the method implemented from the published descriptions, no code ported: Mokhov, Mitchell and Peyton Jones, *Build systems à la carte* (Proc. ACM Program. Lang. 2, ICFP, 2018; the authors' open copy read); the Rust compiler development guide, *Incremental compilation in detail* (its repository carries `LICENSE-APACHE` and `LICENSE-MIT`); the salsa book, *Algorithm* (salsa's repository carries `LICENSE-APACHE` and `LICENSE-MIT`; no crate is adopted); Bazel's documentation on remote caching, hermeticity and sandboxing (the pages read state no licence, so ideas only, two sentences quoted for criticism); and, by title, Mitchell, *Shake before building* (ICFP 2012), Erdweg, Lichter and Weiel, *A sound and optimal incremental build system with dynamic dependencies* (OOPSLA 2015), and Hammer, Phang, Hicks and Foster, *Adapton* (PLDI 2014).

### Souls design-language dossier (`docs/notes/souls-design-language.md`)

Design study only — no text ported, no asset used, no game content
reproduced. FromSoftware titles are referenced as published works for
analysis and criticism. Per-claim licensing is recorded inline in the
dossier; the tiers are:

| Source class | Examples leaned on | License verdict | Use |
|---|---|---|---|
| Developer primary (interviews) | Miyazaki, [PlayStation Blog 2022-01-28](https://blog.playstation.com/2022/01/28/an-interview-with-fromsoftwares-hidetaka-miyazki/); Miyazaki on poison swamps, [Game Informer, 28 January 2022](https://gameinformer.com/2022/01/28/hidetaka-miyazaki-rediscovered-his-love-of-creating-poison-swamps-in-elden-ring); art designer Masanori Waragai on Sen's Fortress trap signposting, [PCGamesN](https://www.pcgamesn.com/dark-souls-remastered/sens-fortress-trap-house) | Publisher ARR | Short attributed quotes only |
| Academic | [Andriano, *Enjoying the Uncertainty*, Games and Culture 2025](https://journals.sagepub.com/doi/abs/10.1177/15554120241226837) | SAGE, paywalled | Cited from abstract; paraphrase only |
| Trade-press design analysis | Patrick Klepek, [Vice, illusory walls](https://www.vice.com/en/article/be-wary-of-liar-the-weird-history-behind-elden-rings-illusory-walls/); [TheGamer, runback timings](https://www.thegamer.com/longest-annoying-soulsborne-boss-runbacks/); [GameRant, soulslikes without a stamina bar](https://gamerant.com/best-soulslike-games-no-stamina-bar/) | ARR | Short attributed quotes; facts/counts paraphrased |
| Level-design analysis | [The Level Design Book — Undead Burg](https://book.leveldesignbook.com/studies/sp/undead-burg) (the teach/test/twist ambush reading, load-bearing for §4.4); James Roha, [*World Design lessons from FromSoftware*](https://medium.com/@Jamesroha/world-design-lessons-from-fromsoftware-78cadc8982df); Matthewmatosis and Joseph Anderson (video essays, via secondary summaries) | ARR | **Ideas-only** — paraphrase + attribute, never transcribe |
| Wikis (permissive) | Fandom souls wikis, Wikipedia | CC BY-SA | Quotable with attribution |
| **Wikis (restrictive)** | **Fextralife** souls wikis | **NOT CC BY-SA** — [ToU](https://fextralife.com/terms-of-use/) grants only personal, non-commercial, non-transferable use | **Ideas-only.** Verified 2026-08-02; do not assume Fandom-style licensing |
| Forums | ResetEra, Steam, NeoGAF, GameFAQs | ARR per poster | Ideas-only, never quoted |
| Minecraft prior art | [SoulsCraft](https://modrinth.com/datapack/soulscraft), [SoulCamps Enhanced](https://www.planetminecraft.com/data-pack/soulcamps-enhanced-1-0/), [Lordran](https://www.planetminecraft.com/project/lordran-dark-souls-v-06/) | per-listing, unverified | Ideas-only; surveyed, nothing adopted |

### Virtual cinematography — the `shot_style` template library

Dossier: `notes/camera-dossier.md`. Every entry is **ideas-only**: nothing was
ported, and nothing below is licensed for porting.

| Source | License (verified) | What it shaped |
|---|---|---|
| **Unity Cinemachine** — [manual](https://docs.unity3d.com/Packages/com.unity.cinemachine@3.1/manual/CinemachineRotationComposer.html) + [`Unity-Technologies/com.unity.cinemachine`](https://github.com/Unity-Technologies/com.unity.cinemachine) | [Unity Companion License](https://docs.unity3d.com/Packages/com.unity.cinemachine@2.9/license/LICENSE.html) — Unity-dependent use only; **reference only, not ported** | The framing-parameter vocabulary and its defaults: screen X/Y, dead zone, soft zone, bias, damping seconds, camera distance, blend styles, and the ClearShot "score the candidates, cut don't blend" model (which we resolve at compile time instead of at runtime). |
| Christie, Olivier & Normand, *Camera Control in Computer Graphics*, Computer Graphics Forum 27(8), 2008 — [author-hosted PDF](https://people.irisa.fr/Marc.Christie/Publications/2008/CON08/870.pdf) | © Eurographics / Wiley; author self-archives | The STAR taxonomy; shot classification by body-part cutoff; line of action; rule of thirds. |
| Galvane, Ronfard, Lino & Christie, *Continuity Editing for 3D Animation*, AAAI 2015 — [AAAI-hosted PDF](https://ojs.aaai.org/index.php/AAAI/article/view/9288/9147) | © AAAI; freely hosted | The only published *numbers* in this area: the 30° rule, the 180° rule expressed as on-screen x-order sign reversal, and the log-normal shot-length model (ASL ≈ 6.6 s film baseline, 2 s fast / 10 s slow, 30 s horizon). Our per-style min/max durations and two proposed DW cut-rule diagnostics come from here. |
| Lino & Christie, *Intuitive and Efficient Camera Control with the Toric Space*, SIGGRAPH 2015 — [PDF](https://cinematography.inria.fr/files/2015/03/toric-space-tog-final.pdf); and *Efficient Composition for Virtual Camera Control*, SCA 2012 — [PDF](https://people.irisa.fr/Marc.Christie/Publications/2012/LC12/efficient-composition-LC-SCA2012.pdf) | © ACM; Inria/HAL self-archived | Closed-form placement of a two-subject shot from the desired on-screen position of each subject — the construction behind the proposed `two_shot` preset. |
| Oskam, Sumner, Thuerey & Gross, *Visibility Transition Planning for Dynamic Camera Control*, SCA 2009 — [PDF](https://people.irisa.fr/Marc.Christie/MASTER-SIF/ARTICLES/Visibility-Transition-Planning-09.pdf) | © ACM | Visibility-aware camera planning: precompute subject visibility, then plan the path through it. We apply the idea at emission time (static world) rather than at runtime. |
| Bares, Thainimit & McDermott, *A Model for Constraint-Based Camera Planning*, AAAI Spring Symposium 2000 — [PDF](https://cdn.aaai.org/Symposia/Spring/2000/SS-00-04/SS00-04-014.pdf) | © AAAI; freely hosted | Constraint-based framing as background for treating a shot's framing declaration as a solvable constraint rather than authored coordinates. |
| Obbe Vermeij (ex-Rockstar North technical director) on the GTA cinematic camera's origin, relayed by [TheGamer](https://www.thegamer.com/grand-theft-auto-cinematic-cam-origins-rockstar-trains/) (fetched, quotes verified; a GamesRadar+ retelling exists but was never successfully fetched — not cited as independent confirmation); community shot names via GTAForums player threads ([1](https://gtaforums.com/topic/672360-cinematic-view-while-driving/), [2](https://gtaforums.com/topic/960102-cinematic-cameras/)) — NOT any wiki (the fandom wiki page was unreachable and the mirror's content is generic); the *Father/Son* camera-rig datamine via [PCGamesN](https://www.pcgamesn.com/grand-theft-auto-v/invisible-truck-camera) and the [rage.re teardown](https://rage.re/t/using-a-truck-as-a-cinematic-camera-in-father-son/269) | Unlicensed web content — ideas-only | Confirms the core architecture: a small bag of discrete shot templates, selected per shot. The *Father/Son* teardown supports the `side_track` preset — Rockstar mounted the camera on phantom vehicles running the chase's own motion recording, because a camera animation cannot retime itself to stay with a subject that changes speed. Note what these sources do **not** support: no public source gives GTA/RDR2 shot durations or cut triggers, so those numbers came from the editing literature above, not from Rockstar. |
| [`shibomb/whole-minecraft-cameraman`](https://github.com/shibomb/whole-minecraft-cameraman) | MIT | **Not adoptable** — a Paper plugin, which ADR-0003 forbids on the player-facing server. Cited only as independent confirmation that "spectate a proxy entity with a smooth teleport duration" is the established technique. Surveyed datapack alternatives were rejected on licence: Cutscene Engine (Modrinth) is All-Rights-Reserved, the PlanetMinecraft camera packs state no licence at all. |

## Organic structures (`tools/spike-organic-voxel at d67aec1e34d6`, research spike)

This is a research spike, not an engine surface. The record is
[`reference/organic-structures.md`](reference/organic-structures.md). Nothing
here ships in a delve.

### Adopted for the organic spike

| Source | License (verified) | What we use |
|---|---|---|
| *Cetotherium riabinini* skeleton 3D scans and digital reconstruction, by Davydenko, Kovalchuk, Otriazhyi and Gol'din; [figshare doi:10.6084/m9.figshare.29644028](https://doi.org/10.6084/m9.figshare.29644028) | **CC0**. Verified 2026-10-02 from the figshare API's `license` field: `{"name": "CC0", "url": "https://creativecommons.org/publicdomain/zero/1.0/"}`. The paper that describes it ([*Scientific Data*, 2025](https://www.nature.com/articles/s41597-025-06086-2)) is CC BY-NC-ND, and none of its text or figures are used. | The mesh that `fetch-mesh.sh` downloads: file 58189099, "Skeleton reconstruction.zip". The download is checked against figshare's own MD5, and the extracted STL against a SHA-256 measured on extraction. The STL is never committed. Voxelised pieces carry it in their `license` block. |
| [NumPy](https://github.com/numpy/numpy) 2.3.3 · [SciPy](https://github.com/scipy/scipy) 1.16.2 | BSD-3-Clause. For SciPy, the GitHub API returns the SPDX id. For NumPy, the API returns NOASSERTION, so the PyPI classifier "BSD License" and the project's `LICENSE` text were read. The wheels also bundle runtime libraries under their own licences. | Array maths, connected-component labelling and filters for the spike's voxeliser. They are fetched by `uv run --with` at the pinned versions, never vendored. |
| [Pillow](https://github.com/python-pillow/Pillow) | MIT-CMU (from the PyPI `license_expression`) | Contact sheets (`sheet.py`) |

### Ported into `delvec sculpt` (spec-0087)

| Source | License (verified) | What we use |
|---|---|---|
| The organic-voxel spike's back half, [`tools/spike-organic-voxel/voxelize.py at d67aec1e34d6`] and the implicit-primitive grid of [`sdf_whale.py`] | GPL-3.0-or-later — this repository's own code (`LICENSE`); the octant fitter is authored, not adopted (see the ObjToSchematic row below) | `crates/delvec/src/sculpt/` is a Rust port of its algorithm: the 2 × 2 × 2 octant least-error fit with its stair and slab cost bias, the thin-plate refit from the solid thickened by one sub-voxel, the island drop, the tone from smoothed normal, openness and seeded noise, and the axis by longest local run. Stair corners come from `delvec::schem::stairs::derive_shape`, which the spike itself ported. Nothing of NumPy's or SciPy's source is ported: the Rust port smooths with a cascade of box filters, labels components by its own flood, and draws its one random stream from the crate's seeded splitmix64 (`grammar::rng`) instead of NumPy's PCG64. |

### Surveyed for the organic spike, nothing ported

| Source | License (verified) | Disposition |
|---|---|---|
| [ObjToSchematic](https://github.com/LucasDower/ObjToSchematic) | BSD-3-Clause (GitHub API; `LICENSE` at `b611b52`) | **Ideas-only by choice.** It is the strongest open mesh-to-schematic tool, but it places full blocks only: `grep -i "stair\|slab"` over `src/` at `b611b52` matches nothing. Sub-block fitting is the whole problem. Its `random` dither uses `Math.random`, which ADR-0006 excludes. The spike's octant fitter is authored. |
| VoxelVision / BlockBlender (Blender add-on) | Paid, closed source | Ineligible. Cited as evidence that stair and slab fitting is what reaches quality. |
| Bloxelizer | No licence found | Ineligible |
| Amulet Editor | "All rights reserved" (`LICENSE`) | Ineligible |
| binvox | Binary only, no source | Ineligible |
| [SDFGen](https://github.com/christopherbatty/SDFGen) | MIT (README) | Not needed. The spike solidifies meshes by labelling the exterior. |
| WorldEdit, FastAsyncWorldEdit, FastAsyncVoxelSniper, goPaint / VoxelSniper (TVPT) | GPL-3.0 / MIT (`LICENSE` files) | Concepts only. They are server plugins, which ADR-0003 forbids on the player-facing server. Arceon has no public source, so its licence is unknown and it is excluded. |
| NHM blue whale skeleton scan (Sketchfab) | CC BY-NC-SA (from the model page) | **Forbidden** (ADR-0013) |
| Pisa *Balaenoptera acutorostrata* scan (Wikimedia Commons) | CC BY-SA 4.0 (from the file page) | **Not admissible.** CC BY-SA is Track-2 for prefabs (ADR-0013). |
| Ingenium North Atlantic right whale skeleton (Sketchfab) | CC BY (from the model page) | Not fetched, because Sketchfab downloads need an account. It is the CC BY candidate for a real large baleen whale. |

## Minecraft

Minecraft is a trademark of Mojang Synergies AB. Delvewright is an independent
project, not affiliated with or endorsed by Mojang or Microsoft. Tooling reads
the creator's own locally-installed client jar for textures and models, and no
texture, model, sound or other game asset is redistributed. The repository does
carry factual data generated from the pinned game's own `--reports` (the
block-state registry, the command tree, item/entity/sound registries), vendored
as the misode/mcmeta row above records and traced in
`crates/delvec/data/PROVENANCE.md`.

The renders under [`docs/media/`](media/doune/README.md) are screenshots of
original content built by the engine, showing Minecraft's textures. Mojang's
[usage guidelines](https://www.minecraft.net/en-us/usage-guidelines) count
screenshots among its assets and allow them to be created, used and shared; they
are shared on those terms.
