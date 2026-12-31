//! Delvewright compiler (`delvec`): staged DSL in, deterministic datapack +
//! server assets out (spec-0002, ADR-0001/0006/0011).
//!
//! Modules — **all of them**, one line each. A partial list is worse than
//! none: it reads as an index, so a module missing from it reads as a module
//! that does not exist, and the twenty-four names this list used to carry
//! were the ones a reader happened to add. `the_module_list_names_every_module`
//! (`tests/it/module_list.rs`) is what keeps it whole.
//!
//! - [`absent`]: the party is every member, present or not — the census of lasting writes onto the present and of picks of one player (`DW1126`/`DW1127`).
//! - [`acts`]: the acts on every walked path — what the party must do, where, and from where it stands (spec-0104), read by `DW0863` and by [`clue`].
//! - [`affordance`]: the engine-fixture class tags and the region-selector exclusion (`DW0545`).
//! - [`analyze`]: deep quest/objective reachability (`DW02xx`, exit 2).
//! - [`approach`]: a body the party talks to faces their approach, or watches it (`DW1025`).
//! - [`assembled`]: the shared assembled-world block model every geometric proof reads.
//! - [`assembly`]: an assembly's hitbox, reach and strike judgements, and its emission (spec-0082).
//! - [`atmos`]: sound-event validation (`DW0326`) and the `delve:art` banner font (`DW0328`).
//! - [`atmosphere`]: a campaign's declared skies (spec-0080) — the attribute, paint and declaration refusals (`DW0928`–`DW0930`), the biome each atmosphere ships as, and the one writer of `fillbiome`.
//! - [`attached`]: every block the build writes is one the server keeps, by the jar's measured `canSurvive` (`DW1002`).
//! - [`authored`]: content a campaign writes in the game's own form — what the engine refuses of it, and the classes a write is judged by (spec-0144).
//! - [`ballistics`]: the one-time ballistic instrument that measured the reach graph's simulator against the pinned jar (spec-0113 §8.2); no build emits it and no CI job runs it.
//! - [`batchstate`]: a generated PackTest that drives an outcome owns every `#party` term the gates on it read (`DW0807`).
//! - [`blind`]: a blinding beside a drop — the reach a `give-effect` of blindness or darkness owes the world it lands in (`DW0943`).
//! - [`blocking`]: `delvec blocking-chart` — per-elevation cutaway floor plans.
//! - [`blockout`]: the derived blockout — the map pipeline's stage nobody authors.
//! - [`blockstate`]: interned block states — the assembled world's block map holds one handle per cell, not one string.
//! - [`bodies`]: a harmless body says what it is — its answers, its answer box, and `DW1055` (spec-0119).
//! - [`bodyclass`]: what a body of every entity type does — solid, how it moves, whom it harms, whether it changes blocks or runs commands — read from `body-classes-1.21.11.tsv` (spec-0148 §8.1).
//! - [`bound`]: `DW0960` — the boundary and the world agree: every place a body is put lies inside a region that returns, and a region that does not return encloses a world nobody can leave (spec-0092 §10).
//! - [`branch`]: branch-complete narrative verification (`DW0480`–`DW0485`).
//! - [`burial`]: is a placed piece's outward solid boundary buried, or declared (`DW0885`)?
//! - [`calibrate`]: `delvec calibrate` — a harvested rehearsal report turned back into anchor + offset patches.
//! - [`camera`]: cutscene camera geometry: the eased dolly and the `shot_style` expansion, shared by emission and validation.
//! - [`cast`]: the NPC scene ledger (`DW0460`–`DW0467`).
//! - [`cellset`]: copy-on-write cell sets and maps for the nav model, a bitset when dense, and a flood's visited set.
//! - [`chain`]: a tick's command chain stays under the game's limit, and one-shot work is split across ticks (`DW0984`).
//! - [`check`]: the bench every judgement of a build runs on, the player tree and the proving tree, and the types that keep what a check yields away from what emission writes.
//! - [`chrome`]: the on-screen strings the engine adds beside the format's own chrome tables, in every language those tables cover.
//! - [`claims`]: a prefab document says nothing its own bytes deny — every byte-asserting key of the document, one rule (`DW0888`).
//! - [`clearance`]: the body-vs-block proof — no body occupies the same space as block geometry (`DW0450`/`DW0451`).
//! - [`click`]: what a click meets first — a use or a blow aimed from an eye at a block, an area, a body or a box the engine stands, answered by one question every consumer asks (spec-0147 §5.3).
//! - [`clickbox`]: the one rule every compiler-placed click box is built by — each face near the block grid pushed one margin past it — and its proof over the shipped bytes that a box is strictly nearer than any block it stands in (`DW1013`).
//! - [`clock`]: the clock binding line — every time value the campaign states, as the clock it resolves to (spec-0081 §5.5).
//! - [`clue`]: a step's stated clue is presented before the step on the main line (`DW1137`, `DW1136`; spec-0143).
//! - [`cohabit`]: one mark, one body — two bodies whose lifetimes overlap may not be declared on one cell (`DW0896`).
//! - [`combat`]: compile-time combat winnability — the arithmetic half of the combat proofs.
//! - [`commands`]: the vendored 1.21.11 Brigadier command tree and its one walk — every parse of a line, as clauses of tree nodes.
//! - [`condition`]: a condition's clauses, read off the one command walk into the atoms the proofs lean on or read at worst, and refused as validity (`DW1154`–`DW1158`); its binding line and `validation/conditions.json` (spec-0145).
//! - [`continuity`]: the NPC location-continuity lint (`DW0351`).
//! - [`cost`]: the build's computed cost, stated before the whole-map stages start and
//!   written as `validation/resource-cost.json` (ADR-0037 §3); nothing measured.
//! - [`craft`]: the craft report — what a proven build found that no document declared,
//!   and what each intent judged (`validation/craft-report.json`, spec-0151 §9).
//! - [`creator`]: the playtest-only creator overlay (`creator-datapack/`).
//! - [`crosshair`]: two things the party must click may not stand where the crosshair cannot tell them apart (`DW0489`).
//! - [`daylight`]: a body the sun kills may not be staged where the sun reaches it (`DW0496`).
//! - [`deathplan`]: `validation/death-plan.json` — the bot tier's contract for dying.
//! - [`design`]: the approved hour is the built hour — the design record against the world's reachable skies (`DW0890`).
//! - [`detail`]: a place is detailed inside the box the whole gave it.
//! - [`dispense`]: a trap's dispenser is fired by a command — its socket, facing and mouth resolved for the emitter, and the refusals of a dispense act that does nothing (`DW1167`) or cannot happen (`DW1166`), spec-0146.
//! - [`eclipse`]: no body stands in front of an affordance the party clicks (`DW0359`), no affordance shares a cell with a sealed gate's hitboxes (`DW0422`), and no two affordances share a cell with each other (`DW0878`).
//! - [`edit`]: the map editor's stage-7 edit-script replay.
//! - [`emit`]: build the `<out>/` output tree (bytes), deterministically.
//! - [`ending`]: an ending reads the run — its inputs, their writers and kinds, its aftermath, and the story worlds that reach it (spec-0108; `DW1029`, `DW1030`).
//! - [`engage`]: a body staged as a fight is one its own vanilla AI will fight under the delve's hour, weather and footing (`DW0920`).
//! - [`entry`]: a condition reads the state of a block a member acts on — the cell holds it as assembled, nothing else writes it, and the party can reach and work it (spec-0148 §7; `DW0426`, `DW0850`, `DW1090`, `DW1091`, `DW1157`).
//! - [`faces`]: does the piece next to this one answer the way out it declares?
//! - [`failure`]: the one type a compiler pass fails with — a DW code and the message that goes with it.
//! - [`finished`]: the checks over the finished tree, each with the kind that says whether it reads emitted files only or authored files too (spec-0144 §2).
//! - [`firework`]: `DW0899` — a rocket bursts in open air, clear of every posted body (spec-0068).
//! - [`flow`]: the branch-coherent flag/quest flow model and the critical-path extraction (`DW0204`).
//! - [`framing`]: what a frame frames — the camera, the occupancy grid a sight line is asked of, the one sight rule, the targets a review names and the frame manifest; and a shot frames its subject — the per-tick shot proof (`DW1033`, `DW1034`) and every assembly's derived `view_range` (spec-0110).
//! - [`freshbody`]: a generated PackTest template's dummy enters with no score on its name.
//! - [`gates`]: `close-gate` gate-block validation — the physical dual of `open-gate`.
//! - [`guarantee`]: which anchors an area's binding guarantees, answered before anything is placed (`DW0889`).
//! - [`gym`]: the metrics gym — a site-plan campaign generated from the metrics table.
//! - [`handback`]: a generated PackTest template lays back the world its drive may have written and leaves nothing scheduled.
//! - [`healthbar`]: a fight's health bar — its emission, and the colour/style vocabulary read from the pinned command tree (`DW0911`).
//! - [`hold`]: how long a cutscene holds the party, per critical-path step — what a step's completion schedules and what its walk passes.
//! - [`holders`]: the holder census — every container and holder entity is loot, a collect, a device, scenery or exempt (`DW1018`, `DW1024`) — and the holder entities a piece carries, owned, summoned and proven takeable (`DW1037`, `DW1038`).
//! - [`hop`]: `DW1103` — a staged body's hop passes through no block at the cell it is placed on (spec-0136).
//! - [`horizon`]: the one place a resolved `horizon` becomes the physical facts the rest of the compiler reads.
//! - [`integrity`]: the emitted call graph is closed — every `function` call points at a function the compiler wrote (`DW0497`).
//! - [`lethal`]: lethal volumes — the proofs a box that kills owes the completability model.
//! - [`light`]: the assembled-world lighting model and the deterministic relight pass (`DW0210`/`DW0211`).
//! - [`lightning`]: `DW0958`/`DW0959` — a bolt strikes clear of every posted body and every block the game would rewrite (spec-0092).
//! - [`link`]: a teleport the route proof takes as a link — the one enumeration of links and gathers, and the cutscene and carry-edge checks (`DW0932`/`DW0933`/`DW0934`).
//! - [`load`]: read a campaign directory into the DSL's `RawCampaign`, keeping the raw bytes for input hashing.
//! - [`r#loop`]: an endless corridor (spec-0086) — the slab, the closed view, identical blocks and light, and the loop's seal and exercise (`DW0945`–`DW0950`).
//! - [`loot`]: container-fill proofs over the assembled world (`DW0431`/`DW0438`).
//! - [`loss`]: a task the story loses — where a `fail-objective` stands so the story worlds date it, an elective act that fails a task as a world of its own, and `DW1112` where no world can.
//! - [`mark`]: a mark stays in the room its anchor names — an offset that leaves its anchor's piece is refused (`DW0897`).
//! - [`massing`]: the L2 massing verbs — declarative control of a pool area's solved jigsaw layout.
//! - [`mayhold`]: what a cell may hold — every block the engine's own writes may lay there, read by the signal rule, the sculk proofs and the light fixtures (spec-0146, spec-0148 §4.2).
//! - [`mode`]: a mode over the path — a step that performs an objective the mode then on holds (`DW1124`), and the mode binding (spec-0140).
//! - [`music`]: what every biome a camera can stand in plays, what each cutscene hears and what each `stop-sound` cuts — the music ledger and `DW1032`.
//! - [`muster`]: what a wave declares, phrased as questions the live bodies are asked.
//! - [`nav`]: compile-time navigation over the solved voxel grid.
//! - [`notes`]: the build's binding notes, printed as said or held by a caller that writes them elsewhere.
//! - [`observer`]: a watching player is out of play everywhere — the positional-selector census a respawn wait owes (`DW0926`).
//! - [`onkill`]: whether a fight comes back, and the `on_kill.fires` judgement it owes (`DW0914`/`DW0915`).
//! - [`owncells`]: a generated PackTest template lays down every world container it reads before it reads it.
//! - [`placed`]: the placements ledger — every block, container item and body the datapack places outside the templates, and every removal, one record each, the command written from the record (spec-0112 §4).
//! - [`plan`]: resolve a validated campaign into the placement + naming model emission reads.
//! - [`play`]: a play as the compiler reads it — its names resolved, the binding line that needs no world, `DW1161` and the `DW0204` a trigger no play pays, and the record `validation/plays.json` (spec-0147).
//! - [`plot`]: a plot is built as it was planned — its parts bound, judged (`DW1074`) and measured into `validation/plot-program.json` (spec-0125).
//! - [`png`]: the deterministic hand-rolled PNG writer.
//! - [`pool`]: a pool draw that seats the same anchored prefab twice (`DW0498`).
//! - [`presence`]: one named character is one body in every story state (`DW1026`).
//! - [`pressable`]: what a player's click reaches at an anchor — the one authority every `strike`/`use` trigger dispatches from.
//! - [`promise`]: an objective keeps the promise its prompt makes (`DW0860`–`DW0863`).
//! - [`pulse`]: a sound that beats over a place — its derived range and listening stations (`DW0994`, `DW0995`).
//! - [`rail`]: rails as a medium — the rail cells of the assembled world joined by their shapes, and the run a pushed minecart takes (spec-0135).
//! - [`raster`]: the shared RGBA canvas and bitmap-text primitives the blocking chart, the contact sheet and a labelled frame draw on.
//! - [`reach`]: what completes a `reach` — the one authority for the volume a body has to be in.
//! - [`recording`]: `DW1104` — a `record-outcome` some story world shows (spec-0137).
//! - [`region_fill`]: what one region write of a block leaves in each cell — a two-high block's halves by course.
//! - [`registry`]: the full pinned-MC item registry and the prefab/anchor metadata.
//! - [`rehearsal`]: the compile-time inventory of every rehearsable cutscene beat and every shot inside it.
//! - [`render_plan`]: `render-plan.json` emission.
//! - [`reserved`]: the engine's own store names — its prefixes, and every name its emitted lines name (spec-0144 §5.3).
//! - [`resourcepack`]: the per-delve skin resource pack.
//! - [`respawn`]: what separates a retry from a soft-lock — the evidence `DW0478` accepts.
//! - [`resting`]: every block the build writes reads as resting on what holds it, by the jar's outlines (`DW1076`, reported).
//! - [`sculk`]: the sculk family works — at rest (`DW0998`/`DW0999`), a catalyst hearing no death (`DW1001`), and the walk's vibrations — spec-0100.
//! - [`seating`]: a horizon and a piece set are a pair — this base cannot seat this pool (`DW0886`), and a declared waterline is not in the bytes (`DW0887`).
//! - [`sections`]: the section store the assembled world is held in — 16 × 16 × 16 sections, a palette and one index per cell, iterated in cell order (ADR-0037 §1).
//! - [`seeding`]: no emitted comparison reads a score entry the emitted pack never creates (`DW0495`).
//! - [`served`]: what the declared view distance costs the host — the pinned server's chunk set, the fitted live heap, the ceiling stated in `server/resources.properties` (spec-0091).
//! - [`sign`]: the sign at a `signs` entry's anchor shows its text (`DW1075`).
//! - [`signal`]: no signal changes a block — no cell that may hold a block originating a redstone signal can power a cell that may hold a block reading one, in a piece at its door or in the assembled world (`DW1047`, spec-0146).
//! - [`skinparts`]: the model-part table every skin and entity texture is drawn to, and the one rule that refuses paint no box samples (`DW0978`) or nobody standing level sees (`DW0979`) — spec-0097.
//! - [`solo`]: a generated PackTest whose drive takes every player's body runs alone, in its own test environment.
//! - [`solver`]: the jigsaw layout solver.
//! - [`stairs`]: the stair-orientation proof over the assembled world (`DW0430`).
//! - [`stake`]: the recovery stake's compile-time placement table and the proofs it owes.
//! - [`standin`]: the party is seen in its own cutscenes — the stand-in a cutscene places for each player, and its lifetime proof (`DW0971`, spec-0095).
//! - [`statepath`]: a numeric gate judged against the writes the path performs before it (`DW0879`).
//! - [`strand`]: a fight the party must win stays where the party can strike it (`DW0924`).
//! - [`surround`]: horizon surround generation — the tiles that dress the world outside the placed pieces.
//! - [`teleport`]: the `teleport` verb's one compile-time obligation, and the ledger saying what it looked at.
//! - [`telling`]: what the dialogue tells the player — a question gets an answer (`DW0981`), a name is told before it is used (`DW0982`).
//! - [`textfit`]: on-screen text that does not fit what draws it (`DW0330`/`DW0331`).
//! - [`textures`]: a delve wears its own textures — `world.textures[]` against the pinned client's census and the campaign's files (`DW0939`/`DW0940`/`DW0309`), the pack entries, and the comparison sheet (spec-0084).
//! - [`timeline`]: per-effect-timeline gate state — the static half of the `close-gate` model (`DW0410`).
//! - [`trap_trigger`]: a trap's trigger cell holds the block its trigger kind names (`DW0917`).
//! - [`traversal`]: a walked leg may only contain moves the body walking it can make (`DW0452`/`DW0453`).
//! - [`trial`]: a trial holds a play to its content — the form each step kind is made by on the pinned server, the refusal of a step no trial can perform (`DW1164`), the instrument, and the trial packs and plan (spec-0149).
//! - [`view`]: the CPU render surface — the visual channel that ships in the one binary a creator installs.
//! - [`watch`]: runtime-watch coverage of per-object bodies, in two tiers.
//! - [`watching`]: a still body that turns to face the nearest player in reach (spec-0101).
//! - [`waypoints`]: the compiler-proven critical-path waypoint polyline, as validation metadata.
//! - [`ways`]: what a campaign does with a piece's contingent ways.
//! - [`writes`]: what each clause of the pinned command tree writes — the write-class table and its completeness over the tree (spec-0144 §5.2).
//! - [`wrongside`]: which side of a sealed shortcut door a player is standing on.

pub mod absent;
pub mod acts;
pub mod affordance;
pub mod analyze;
pub mod approach;
pub mod assembled;
pub mod assembly;
pub mod atmos;
pub mod atmosphere;
pub mod attached;
pub mod authored;
pub mod ballistics;
pub mod batchstate;
pub mod blind;
pub mod blocking;
pub mod blockout;
pub mod blockstate;
pub mod bodies;
pub mod bodyclass;
pub mod bound;
pub mod branch;
pub mod burial;
pub mod calibrate;
pub mod camera;
pub mod cast;
pub mod cellset;
pub mod chain;
pub mod check;
pub mod chrome;
pub mod claims;
pub mod clearance;
pub mod click;
pub mod clickbox;
pub mod clock;
pub mod clue;
pub mod cohabit;
pub mod combat;
pub mod commands;
pub mod condition;
pub mod continuity;
pub mod cost;
pub mod craft;
pub mod creator;
pub mod crosshair;
pub mod daylight;
pub mod deathplan;
pub mod design;
pub mod detail;
pub mod dispense;
pub mod eclipse;
pub mod edit;
pub mod emit;
pub mod ending;
pub mod engage;
pub mod entry;
pub mod faces;
pub mod failure;
pub mod finished;
pub mod firework;
pub mod flow;
pub mod framing;
pub mod freshbody;
pub mod gates;
pub mod guarantee;
pub mod gym;
pub mod handback;
pub mod healthbar;
pub mod hold;
pub mod holders;
pub mod hop;
pub mod horizon;
pub mod integrity;
pub mod lethal;
pub mod light;
pub mod lightning;
pub mod link;
pub mod load;
pub mod r#loop;
pub mod loot;
pub mod loss;
pub mod mark;
pub mod massing;
pub mod mayhold;
pub mod mode;
pub mod music;
pub mod muster;
pub mod nav;
pub(crate) mod nbtread;
pub mod notes;
pub mod observer;
pub mod onkill;
pub mod owncells;
pub mod placed;
pub mod plan;
pub mod play;
pub mod plot;
pub mod png;
pub mod pool;
pub mod presence;
pub mod pressable;
pub mod promise;
pub mod pulse;
pub mod rail;
pub mod raster;
pub mod reach;
pub mod recording;
pub mod region_fill;
pub mod registry;
pub mod rehearsal;
pub mod render_plan;
pub mod reserved;
pub mod resourcepack;
pub mod respawn;
pub mod resting;
pub mod sculk;
pub mod seating;
pub mod sections;
pub mod seeding;
pub mod served;
pub mod sign;
pub mod signal;
pub mod skinparts;
pub mod solo;
pub mod solver;
pub mod stairs;
pub mod stake;
pub mod standin;
pub mod statepath;
pub mod strand;
pub mod surround;
pub mod teleport;
pub mod telling;
pub mod textfit;
pub mod textures;
pub mod timeline;
pub mod trap_trigger;
pub mod traversal;
pub mod trial;
pub mod view;
pub mod watch;
pub mod watching;
pub mod waypoints;
pub mod ways;
pub mod writes;
pub mod wrongside;

/// This compiler's version (reported by `--version`, stamped in `manifest.json`).
///
/// Derived from `crates/delvec/Cargo.toml`'s `[package] version` at compile
/// time — the crate manifest is the one source of truth, so this can never
/// drift from the release identity the way a hand-typed literal can: a version
/// bump in `Cargo.toml` beside a hard-coded constant is a release identity that
/// never reaches a single emitted artifact.
pub const DELVEC_VERSION: &str = env!("CARGO_PKG_VERSION");

/// The pinned Minecraft version (ADR-0009).
pub const MC_VERSION: &str = "1.21.11";

/// The MC 1.21.11 data pack format (`pack.mcmeta`) as `[major, minor]` = 94.1.
///
/// 1.21.11's `version.json` reports `data_major: 94, data_minor: 1`. Packs whose
/// format is newer than 81 MUST declare `min_format`/`max_format` (verified live
/// on a 1.21.11 server: a bare `pack_format` is rejected with "Pack declares
/// support for version newer than 81, but is missing mandatory fields min_format
/// and max_format"). Both are emitted as `[major, minor]` arrays.
pub const PACK_FORMAT: [u32; 2] = [94, 1];

/// The MC 1.21.11 structure `DataVersion` (see `data/PROVENANCE.md`).
pub const DATA_VERSION: i32 = 4671;

/// The DSL version this compiler implements (re-exported from the DSL crate).
pub const DSL_VERSION: &str = delvewright_dsl::DSL_VERSION;
