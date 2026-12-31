# `/new-delve` — the workflow

**Audience: internal (agents, planner).** Model tiers, subagent dispatch and
pipeline plumbing are in scope here and nowhere player-facing (CLAUDE.md: one
reader per document). This is a **current-state record**, the same class as
`compiler.md` — it describes the skill as it is checked in, not the one we
intend to build.

The page itself lives in THIS repository, inside the Claude Code plugin a
creator installs from a marketplace: the spine at
[`.claude/skills/delvewright/skills/new-delve/SKILL.md`](../../.claude/skills/delvewright/skills/new-delve/SKILL.md),
its bundled `references/` and `scripts/`, and `versions.toml` beside it naming
the one engine it is proven on. That is ADR-0014's form executed by spec-0063,
and ADR-0027 §2 is why it lives here rather than in the content repository: the
page reaches dozens of paths under the engine tree (`check-skill-page.py` prints
the count), and a copy of any of them would be a second authority for a file sitting on the same disk. A creator
clones nothing to get it — `/plugin marketplace add` and `/plugin install` put
it in Claude Code's own cache. `tools/ci/check-skill-page.py` is the one gate over
it, in this repository, judging it against the engine at `[engine].ref`.

## The release order, and the property it buys

**The page a creator receives is a released tree, and the engine it installs is
a released engine the page was proven on.** The marketplace entry is a
`git-subdir` source whose `ref` is the plugin's own release tag,
`delvewright--v<plugin.json version>`; the `versions.toml` inside the bytes that
tag delivers pins `[engine].ref`, the engine release every rule of
`tools/ci/check-skill-page.py` judged the page against. The two are different
commits, held compatible by the gate rather than by construction (ADR-0038
§2–§3): a page green against the engine at its pin is a page proven on it.

The plugin is released on its own clock (ADR-0038 §1, §4). For a plugin
release, in order:

1. **A pull request prepares it.** It moves `plugin.json` `version` forward
   from the newest `delvewright--v*` tag (patch for a fix, minor for a change
   in what a creator can do), moves the entry's `ref` to
   `delvewright--v<version>`, and writes the `## delvewright <version>` entry
   of `RELEASE-NOTES.md` as a summary for the reader — `### Highlights`, then
   the changes grouped — never the merged titles. It merges on the same terms
   as any page change. `check-skill-page.py` rule 11 holds the version above
   every release of the line, rule 12 holds the entry to the tag the version
   derives, and `tools/ci/check-release-notes.py` judges the entry where it is
   written.
2. **The release is dispatched on the merge commit**, as the next act.
   `release.yml` takes the commit, refuses one whose checks are not all green
   (`tools/ci/assert-proven-on-main.py`), and `tools/ci/check-plugin-release.py
   --online` refuses before anything is written: a commit off `main`, a tag
   already written, a version not above the line's newest, an entry that does
   not name the tag, a pin whose engine Release is not published. Then
   `check-skill-page.py --online` runs at the commit, the notes are read
   (refused without the entry), the tag is written at the commit and the
   Release created, never Latest. It writes to no branch and needs no engine
   release.
3. **Nothing follows.** No commit re-points the entry. `main` moves on; a page
   edit merged afterwards leaves the version alone, is counted by rule 11 as
   drift ahead of the tag, and reaches creators with the next plugin release.

For an engine release whose page must reach creators, the same pull request
also names the engine's unborn tag (`[engine].ref` and `[engine].version`,
ADR-0029 §3) and writes the engine's entry; the engine release is dispatched
first, the plugin release after it on the same or a later `main` commit,
because the plugin ships only at a published engine. A pin onto an engine
release already written is admitted the moment the page is walked against it,
with no version condition on the engine's side.

**Between step 1 and step 2 a fresh install is refused, not broken** — measured
on the pinned Claude Code (ADR-0029 §4): `claude plugin install` exits 1 with
`Failed to clone repository for git-subdir source: … fatal: Remote branch <tag>
not found in upstream origin`, and nothing is installed. An existing install is
untouched: `claude plugin update` fails the same way and keeps the bytes and
the version it had.

**A newer page reaches an existing creator when the entry's `ref` resolves to a
tree whose `plugin.json` `version` differs from the one they hold** — an
unchanged version is not an update, measured. Every plugin release moves the
version, so every plugin release reaches every installed creator; a creator who
holds 1.15.0 from `delvec--v1.15.0` receives 1.15.1 on `/plugin marketplace
update delvewright` then `/plugin update`. A fixed page is held by adding the
marketplace at the plugin's own tag, `stellarfeline/delvewright#delvewright--v<version>`.

This file stays beside it rather than in it: it is about how an agent driving
the page splits the work, which is engine-side planner material and is
deliberately not on the page.

Two things it is deliberately not: a spec (nothing here is a decision being
proposed) and a tutorial (a creator never reads it).

**This file is where the delegation architecture lives, and the only place it
lives.** The skill page is written for one person with this repository and
nothing else, so it carries no model tiers, no subagent dispatch and no worker
roles — §2 below is that material, and it is a description of how an agent
driving the skill splits the work, never a step on the page.

**The page's spine is thirteen numbered steps in one contiguous block**, printed
in the order they are performed, with every reference section behind them. The
numbers used throughout this file are those. One branch is decided before
step 1 — whether the campaign already carries an approved `design/` directory —
and it is stated on the page before Init ends. The map is a site plan on every
campaign (ADR-0032); the page offers no other placement route.

---

## 1. The whole run on one screen

```mermaid
flowchart TD
    P([prompt]) --> M{thin or detailed?}
    M -->|thin| SH[SHOWCASE brief:<br/>query live schema, exercise breadth]
    M -->|detailed| HB[honor exactly what it pins,<br/>showcase nothing extra]
    SH --> WS
    HB --> WS
    SH --> IN
    HB --> IN
    IN[["Init — one binary, delvec,<br/>client jar, reference-image path,<br/>content symlink"]]
    IN --> WS
    WS[["1 · workspace in the CONTENT repo<br/>campaigns/campaigns/id/<br/>documents + GENERATION.md + DESIGN.md"]]

    WS --> P2
    subgraph P2 ["2 · placement — the site plan"]
        direction LR
        SP[map reference --> geometry-brief --> layout-graph --> site-plan]
    end
    P2 --> L
    subgraph L ["3 · story"]
        direction LR
        S2[npcs] --> S3[classes] --> S4[quest-plan]
    end

    L --> AG{{"4 · DESIGN GATE<br/>story + every scene, near AND far<br/>an explicit yes"}}
    AG -.not confirmed.-> L
    AG --> C
    subgraph C ["5 · content"]
        direction LR
        S5[quests] --> S6[dialogue]
    end
    C --> SR{{"5b · SCRIPT REVIEW<br/>a fresh reader, only when the story was invented"}}
    SR -.finding.-> C
    SR --> F["6 · delvec fmt — EVERY campaign"]
    F --> A["7 · delvec analyze<br/>reachability / deadlock / dark mitigation"]
    A --> B["8 · delvec build -o $DELVE_OUTPUT<br/>must exit 0"]
    B --> CAM["8b · showcase cameras<br/>one per approved image"]
    CAM --> D["9 · detail — every place<br/>N authors at once, commits one at a time"]
    D --> G8{{"10 · MACHINE LADDER<br/>PackTest / bot / branch runs"}}
    G8 --> G7{{"11 · BRANCH CHRONICLE<br/>only when branch_points exist"}}
    G7 --> G9{{"12 · VISUAL REVIEW<br/>POV sequence first"}}
    G9 --> G10([13 · storybook, staging gate, play commands<br/>the first play is the finished first version])
    G7 -.finding.-> C
    G8 -.content bug.-> C
    G8 -.toolchain bug.-> ESC[[STOP and escalate<br/>never work around]]
    G9 -.document-level finding.-> C
```

The dotted edges are the point of the diagram. Every gate's failure path goes
**back into the DSL**, never into the output: no hand-edited mcfunction, no
patched `.nbt`, no weakened check, no rerolled seed (CLAUDE.md debug doctrine).
The one path that does not loop back is a toolchain bug, and it stops content
work entirely.

## 2. Who does what

| Role | Model | Owns |
|---|---|---|
| **authoring agent** (main) | session model | theme, beats, personas, quest-plan intent, stage summaries, **all user interaction** — the opening check (A1), the design gate (A2) and the hand-over (H), and no other ask; every technical decision is its own, recorded under `DELVEWRIGHT_DEBUG` (spec-0122 §2, §4) — the branch chronicle review, visual judgment |
| **dev subagent** | `opus` | the mechanical write of each stage's JSON + the `delvec validate` repair loop |
| **test subagent** | `sonnet` | the machine ladder (step 10) — keeps long server logs out of the authoring context |
| **script reviewer** (step 5b) | session model | the script read as a player meets it, from the handout `scripts/script-review.py` writes and nothing else (`docs/reference/script-review.md`): a fresh `general-purpose` agent per round, launched with the Agent tool on the one line the script prints, writing `review.md` beside the handout; the main agent revises or answers each finding and launches the next round on a new handout, never the same agent and never a fork, which would hand the reviewer the design |
| **per-place author** (step 9) | session model | one place's grammar program, from that place's handout and nothing else (spec-0121): a fresh `general-purpose` agent per place per attempt, launched with the Agent tool on the one line `scripts/handout.py` prints. **Up to N run concurrently**, N the `concurrency:` line `delvec allocation --all` prints; each checks with `delvec detail --check`, which writes nothing, and the main agent **commits serially** with `delvec detail`, one return at a time; a commit that refuses is handed back to the next fresh agent, never repaired by the main agent, which reads no program and no handout (spec-0122 §6) |

One hard rule on top: **a subagent never runs a higher tier than the main agent.**
Main on `sonnet` clamps every subagent to `sonnet`.

Three steps are explicitly non-delegable, for the same reason in every case —
delegating them would hand the design's intent to somebody who never held it:

- **Step 4, the design gate.** It exists to put the design in front of the
  reviewer in the medium they review in; a subagent that never held the design
  cannot compose that walkthrough.
- **Step 11, the branch chronicle review.** Narrative judgment against
  `DESIGN.md`.
- **Step 12, visual review.** Judging a frame is the whole task.

None of the model tiers appears on the skill page, and that is deliberate: a
person following the page does the work themselves, and the page reads
identically either way because every step is written as work to do rather than
as work to route. **Two dispatches are on the page**, because each is the
procedure and not a routing choice: step 5b's script reviewer and step 9's
per-place author. The page carries the Agent call shape — a fresh
`general-purpose` agent, the printed prompt, never a fork — and no tier; the
creator's own session is where those agents run, so a page that left them out
would describe steps nobody could execute.

## 3. Inside one stage

```mermaid
flowchart LR
    SC["delvec schema --stage n<br/>ALWAYS — never from memory"] --> D[/"brief to dev subagent:<br/>creative intent<br/>+ Writing craft verbatim<br/>+ this campaign's posture note"/]
    D --> W[subagent writes stage JSON]
    W --> V{"delvec validate"}
    V -->|"DW####"| F[fix by diagnostic code]
    F --> V
    V -->|"clean, or only the<br/>step-3 residue"| SUM[3–6 line summary to the user]
    F -.->|3 failures on the SAME code| TH[[stop patching syntax —<br/>the DESIGN is wrong]]
    SUM --> NEXT([next document])
    NEXT -.after quest-plan.-> GATE([the design gate — step 4])
```

`schema --stage <n>` first, every time, is what keeps a document from being
written against a DSL surface that has since moved. The page also points at
`delvec metrics --gym <dir>`, which writes nine complete, buildable campaign
documents in one command — the worked example the page itself does not print. The three-strikes rule on one
diagnostic code is the loop's own anti-thrash guard.

**The loop's exit condition is not "clean" from `quest-plan` onward, and that
is why the page names the residue.** Stage 4 plans quests that stage 5 expands,
so between them a campaign necessarily carries one `DW0150` naming every planned
quest and `DW0818` for every beat and quest-gated way the graph borrows from
an unwritten mission. Neither is a repair anybody
owes and neither has a stub: the cheapest-looking escape, writing schema-minimal
stage-5 quests, is refused again by `DW0481` and `DW0460` and leaves the
campaign with strictly more errors than it had. `DW0150` says all of that in its
own message. `DW0152` also appears at that point and is a different case — a
one-node tree with empty `options` is accepted, so it is the author's choice
whether to carry it to the gate.

A loop whose exit condition is a green run therefore cannot terminate at stage
4, and the design gate is reached with a campaign that does not validate, on
purpose. The page's *Where step 3 ends* is what says which codes are allowed to
be in that residue, and everything outside it is still a repair the loop owes.

## 4. What each gate actually proves

The value of this table is the right-hand column. A gate that is trusted for
something it does not check is how a green run ships a broken delve.

| # | Gate | Proves | Does **not** prove |
|---|---|---|---|
| 4 | design gate | that the owner has seen the design **in the medium she reviews in** — the whole story, every scene, near view and far — and said yes. The images at *this* gate are **reference images**: concept art drawn from the scene description before any prefab exists, optionally by `tools/creator/refimg.py`. A render is a candidate prefab imaged by `delvec render`, and belongs to curation later. **The approved images are then committed to `campaigns/<id>/design/`** with the approval date and the approved names. The engine also reads that approval (spec-0061): `design.json` records one row per approved image with the `time` and `weather` it was drawn under, written in the same act as the approval (`references/design-gate.md`), and `DW0890` refuses at the next `delvec validate` when the skies the built world reaches and the skies the rows state are not equal, or when a row and a file do not answer to each other. A demo level is a test level whose `docs/demo-levels.md` row is its design: it still gets the walkthrough and the yes, and commits nothing to `design/` (`references/design-gate.md`) | nothing, if it was built from orbit renders. "Is the set pretty" is a different question from "what does a player walking in experience". And **nothing at all in a later session, if the approval was never persisted**: `refimg` writes to a gitignored directory, so an approval left in a published page is unreachable by every round that follows it |
| 5b | script review | that a reader who never held the design met the script as a player meets it — the documents rendered in play order, nothing of `DESIGN.md`, a persona or a `happening` — and found nothing rated 3 or 4 on the questions of `docs/reference/script-review.md`, or that each finding still standing is answered in `GENERATION.md` with its reason; and that it ran only because the creator wrote the story, by the rule on `references/script-review.md` | that the delve is fun: one reader's severities order the author's work and the playtest measures the rest; whether the prompt gave the story, which is the creator's reading of the prompt against the plan and nothing checks; anything the design record says that the script does not carry |
| 7 | `delvec analyze` | the quest graph is reachable, no deadlock, darkness is mitigated | that any of it is *good* |
| 8 | `delvec build` | the DSL compiles to a datapack | nothing about play |
| 11 | branch chronicle | every branch's storyline is coherent **in sequence**, and every branch-divergent dialogue line is licensed by a chronicle line, cited by number in `GENERATION.md` | anything on a branch with no rows — an empty table is a **fail**, not a pass |
| 10 | machine ladder | PackTest green; the bot completes the critical path; it survives `die-retry`; every declared branch was walked | that a wave IS what the document says — read `encounters[].declared_facts` and `muster_findings` in the run report. `declared_facts: 0` over a campaign with waves means the muster asked nothing of any body, which is not a pass; an empty `muster_findings` beside a non-zero count is. The ladder asserts nothing about whether a fight can be won — that is the owner's hour |
| 12 | visual review | the frame matches the shot's `expect` — **read the POV sequence in route order first**, orbit renders second | `DW0308` proves a camera path is air, not that the shot points at the subject — an inside-out cinematic is fully DW-green |
| 13 | hand-over — staging gate and storybook marker | the staging gate has run on the build being handed over, because the two sanctioned 25565 binders — `tools/creator/playtest-server.sh up`, which runs the gate itself, and `validation/owner-play.yaml`, which runs `validation/staging-admission.sh` before either port-publishing service starts — both refuse a build with no admission token minted for that exact tree; hand-over follows steps 10–12 green, so the first play is the finished first version; and the storybook's engine-version marker tells the host which engine they need, and the player which Minecraft to install | nothing mechanical. A red gate is the list of defect classes the playtester is unprotected from, drawn from every finding ever reported on any campaign; it refuses only where an object of the class is PRESENT and nothing binds to it. A campaign that contains none of a class's objects reads `INAPPLICABLE` — counted, named in the token, announced at boot, and not a refusal: absence of an optional surface is a design choice, and a required one cannot be absent from a build that compiled. The marker is verified by `tools/creator/check-storybook-version.py`, which is the thing that stops a stale one |

Step 11 exists because of the **decompilation principle** (spec-0025): the
compiler renders the compiled DSL *back into natural language*
(`out/validation/world-chronicle-<k>.md`, one per story world), and the review compares like
with like — NL against NL. Nobody mentally compiles DSL.

### The rule the three judgment gates share

Each renders **compiled reality back into the reviewer's own medium**, and the
review compares like with like: prose against prose for the chronicle, frames
against the route for the visual tier, a scene walkthrough against the design for
the Artifact. The test to apply before adding any review step — *what does the
compiler emit that shows the reviewer the compiled reality in their medium?* If
the answer is "they read the DSL", the step is designed wrong, because nobody —
model or human — reliably compiles DSL in their head.

The same rule has a second edge: **a structural device enters a campaign only
behind a green machine gate.** Never
author it now and prove it later. The owner's QA hour is the scarce resource
this pipeline exists to protect, and an unproven device spends it on something a
test should have caught. A design wanting a device whose gate does not exist is
a capability gap, reported as one.

## 5. Artifacts of record

Generated campaigns live in the **content repo**, never here (CLAUDE.md
forbidden zone). `campaigns/` is a symlink to a `delvewright-campaigns` checkout.

| File | What it is |
|---|---|
| six stage JSONs — plus the optional stage-7 `world-edits.json` whenever the map editor was used (the island ships one), the map-pipeline documents every campaign carries (`geometry-brief.json`, `layout-graph.json`, `site-plan.json`, and `detail-plan.json`), and `design.json` once a design is approved; `delvec validate` covers every stage document a campaign directory holds | **the artifact of record** — the delve must rebuild byte-identically from them with no LLM (ADR-0006/0012) |
| `DESIGN.md` | the single authoritative design document; every round conformance-reviews against it |
| `GENERATION.md` | prompt verbatim, date, `dsl_version`, decisions, the **posture note**, the chronicle citation table, the **findings ledger** |
| `README.md` | the storybook — reader-facing, background only, opens with the engine-version marker |

### The map is a site plan

**The whole map is confirmed on a reference before it is composed**, and that is
the first act, not a preliminary: a composition program written without one has
no criterion to be judged against. The reference is **several single full-frame
views of the one subject, generated in sequence** — never one canvas cut into
panels, which spends most of its resolution on gutters and makes one bad panel
cost the whole sheet. View 1 comes from the prompt alone and is confirmed for
style; every later view is generated from the prompt plus **view 1**, anchored on
it by interaction id, never on the view before it, since chaining view to view
compounds drift rather than bounding it. Each view is framed for what it shows,
per call. The trade is stated where the step is: co-generating views in one
canvas guaranteed they agreed about *geometry*, and sequential generation
guarantees only *style*, so the geometric facts live in the written brief below
and a drift is checked against text. Confirmed views and their sidecars are
committed to `campaigns/<id>/design/reference/`.

Every campaign then writes **three documents the six-stage loop does not have**,
and the skill carries the pipeline as a workflow step rather than as a note: a
`geometry-brief` (the whole's written design reduced to checkable numbers), a
`layout-graph` (the space as places and connections, before any coordinate
exists) and a `site-plan` (the geometric embedding, and the whole map's design of
record). They are authored in that order and the order is not advice — a plan
validates only against a graph and a brief, and there is no blockout document at
all, so no later stage can reach green first. The geometry is derived by
`delvec build`, which also runs the battery over the bytes it laid.

`tools/ci/check-skill-page.py` binds this in the direction that actually
drifts: every campaign stage document the engine defines must be named in the
skill, with `Stage::name` as the denominator — read out of the engine at the
page's `versions.toml` `[engine].ref`, the tag an author's Init I2 checks out.
Every other gate on that pair asks whether the skill's claims are real; this one asks whether the engine's surfaces are driven,
which is the question a skill written once and an engine that keeps moving needs
somebody to ask.

A campaign has **one placement authority**, and on this page it is the site
plan (ADR-0032): the engine's `areas[]`, which seats prefab pieces from a pool
on the compiler's fixed stride, is an assembly surface the page does not
present. A one-building map is a plan of one box and no seam. Three things
about the six stage JSONs follow, and none of them is optional:

- **`world.areas` is empty.** Declaring both is refused (`DW0839`) — `areas[]`
  seats pieces on the compiler's fixed stride and the plan seats the derived
  blockout in its own region, so a world with both has two answers to every
  question about where something is.
- **The campaign's one area is `area/site`.** NPCs stand in it and planned
  quests belong to it; there is no other.
- **Content binds to anchors nobody authored.** The blockout is derived, so
  there is no prefab metadata to name an anchor: the derivation synthesizes one
  per reached place (`anchor/node-<place>`; scenery has none), a gate region over every gated connection's bar
  (`anchor/seam-<edge>`, spec-0107), the far-side affordance's footing on a one-sided one
  (`anchor/unlock-<edge>`), and the campaign's `spawn`. Those are the names to
  write, and validation resolves against exactly the set the derivation places.
  Every gated connection must be opened by something naming its seam
  (`DW1028`).

Nothing else about authoring changes: the quest, gate and shortcut surfaces do
not know where the map came from.

**The numbers a campaign is built to are the metrics table's**, and they are
provisional until the metrics gym has been walked — every build says so
(`DW0813`). `delvec metrics --gym <dir>` generates that gym: a site-plan campaign
built from the table itself, and the only artifact a walk can calibrate the
standard on. It reports what the table defines that it instantiates nothing of
(`DW0840`), against the whole table, so a standard nothing can be built from is
visible rather than assumed walked.

## 6. Tools come in two classes

The class decides how a tool enters this file:

- **LLM-facing tools are workflow steps, not options.** Where the skill says
  "always", skipping it is skipping validation.
- **Human-in-the-loop tools are offered, never required.** One line at the right
  moment saying the tool exists and what it would catch — then keep going. Never
  block, never wait for a use/don't-use answer.

The skill indexes them **by symptom**, not by name, so an agent reaches for one
without knowing it exists. The full inventory is `docs/reference/tools.md`.

## 7. Rounds

Generation is round 1. Everything after is an iteration round, and the rules are
in `docs/reference/playtest-methodology.md`. The load-bearing ones:

```mermaid
flowchart LR
    F([owner finding]) --> T{triage, the day it arrives}
    T -->|content: a field, or the<br/>campaign's own content| FIX[fix in the campaign]
    T -->|capability gap| ENG[[engine work lands BEFORE<br/>the next playtest — or the round<br/>summary says per item: still open,<br/>do not test this]]
    FIX --> GEN[instance fixed]
    GEN --> GF{general form}
    GF -->|becomes a diagnostic,<br/>re-run against the CURRENT build| CLOSED([closed])
    GF -->|instance only| RISK[[recorded as a risk item<br/>at the next staging review]]
```

A finding the documents have no field for is content: it is written as the
campaign's own (`docs/reference/authored-content.md`). A capability gap is only
what the campaign cannot hold.

Plus: **audit the full ledger from round 1** before staging any build — never
from the last round only.

## 8. Where this workflow is still hand-carried

Not a proposal — an inventory.

1. **Steps 7 and 9 are judgment, and the skill can only tell an agent to look.**
   Everything else has a machine behind it. These two have a checklist.
2. **The step-4 walkthrough is composed by hand.** Assembling the story and the
   near/far frames is the authoring agent's own composition, with no
   template and nothing checking that every scene actually got a pair of images.
   `tools/creator/refimg.py` draws the individual reference image, and the multi-view
   sequence a whole subject needs is a workflow step with its anchor and its
   per-view frame written down — but it needs a human iterating on the prompt,
   and it composes nothing.
3. **Storybook art is a two-pass flow the agent drives** — `delvec cameras` and `delvec panorama` with no flag (quick) to judge layout, then `--hq` on each for the shipped frames, drawn by `delvec` itself (`docs/reference/tools.md` §4a); choosing the frame is still a person's judgement, and nothing composes the page.
3a. **Whether the script review runs is the creator's judgement**, read off the
   prompt against the plan by the rule on `references/script-review.md`, and
   recorded in `GENERATION.md` as one line; nothing reads the prompt to check
   it. The handout itself is derived (`scripts/script-review.py`), and the
   script's play order is the documents' declared order, not the compiler's
   replay, which does not exist before the build.
4. **The ladder's project id is chosen by hand** (`dw-<campaign>-r<round>`).
   Required everywhere, defaulted nowhere — deliberately, since a shared default
   is a collision between ladders.

4a. **The inter-area crossing rule lives in prose and in nothing a document can
   state.** A crossing is emitted on the earlier objective of a consecutive pair
   whose areas differ, and only when the later area's piece resolves an entry
   point. The live schema export contains **zero** occurrences of `transport` or
   `inter-area` across every stage, so an author told to generate against the
   schema has no spelling for the concept and no way to be refused by one. A
   campaign this page builds has one area, `area/site`, so the page no longer
   states the rule; it stands in `compiler.md`, where the `areas[]` surface
   lives.

4b. **`collect` + `container` is satisfiable by very few pieces in the shipped
   library.** Few prefabs stand an anchor on a chest or barrel, fewer than
   contain one anywhere, and some declare an anchor named `anchor/chest` over
   air; the library is read, not counted here. The page therefore names the three shapes a
   `collect` can take rather than prescribing the one the library mostly cannot
   satisfy. Nothing in the engine reports this shape at authoring time; it
   arrives as `DW0438` at build.
5. **The engine-version floor is too low.** The frontmatter carries
   `metadata.requires_delvec`, and `tools/ci/check-skill-page.py` tests every
   subcommand and long flag the page names against the engine at the pin, so a
   subcommand introduced after the declared floor still passes; this repo has
   only one engine to test against.
