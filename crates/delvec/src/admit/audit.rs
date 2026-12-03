//! The mechanical **NBT palette audit** — the CI gate for community prefabs
//! (spec-0007 community contract).
//!
//! The block checks over a converted `.nbt`:
//!
//! 1. **Hard-forbid** (`DW0731`, always an error): the code-injection vectors the
//!    task/spec name — **command blocks**, **structure blocks**, and
//!    **NBT-bearing spawners**, plus any block entity carrying an embedded
//!    `Command`. The recursive `Command` / spawn-NBT scan is the **exact** one the
//!    `delvec schem` conversion strip uses (reused from that crate, no drift).
//! 2. **The block exists** (`DW0733`, `DW0734`) and **writes its shape**
//!    (`DW0735`): judged against the pinned registry. Every block of the pin
//!    outside the hard-forbid list is admitted: no list of building blocks
//!    stands between a creator and a vanilla block.
//!
//! ### Jigsaw is deliberately NOT hard-forbidden here (flagged policy)
//!
//! The conversion strip forbids `jigsaw` because a *raw community schematic* has no
//! business carrying sockets (we carve those during admission). But the admission
//! audit runs on **library prefabs**, whose jigsaw blocks are the legitimate
//! sockets the compiler's solver mates — and a jigsaw block entity cannot carry a
//! `Command`, so it is not an injection vector. Jigsaw is therefore treated as a
//! normal block here; only command/structure blocks and NBT-bearing spawners
//! hard-fail. A bare `spawner`/`vault` block (no spawn NBT) is a block like any
//! other, matching "NBT-bearing spawners".
//!
//! The audit is pure and deterministic. It emits a machine-readable
//! [`AuditReport`] (stdout JSON) plus per-finding [`Diagnostic`]s (stderr).

use std::collections::{BTreeMap, BTreeSet};

use crate::schem::blocks::{DW_SHAPE_OMITTED, DW_STATE_PRE_PIN, LoadedId, StateJudgement};
use crate::schem::convert::{forbidden_nbt, strip_ns};
use crate::schem::nbt::Nbt;
use crate::schem::split::TilePart;
use serde::Serialize;

/// Block **names** (namespace-stripped) that hard-fail the admission audit: the
/// command blocks and the structure block. (Jigsaw is a legitimate socket; a
/// bare spawner carries no spawn NBT — see the module docs.)
const HARD_FORBID_BLOCKS: &[&str] = &[
    "command_block",
    "chain_command_block",
    "repeating_command_block",
    "structure_block",
];

/// **Whether the admission audit hard-forbids a block** (`DW0731`), by id,
/// with or without its namespace and state: the one answer to "which blocks
/// may a piece not carry", which every block of the pin outside this list is
/// not asked.
#[must_use]
pub fn hard_forbidden_block(id: &str) -> bool {
    let base = id.split('[').next().unwrap_or(id);
    HARD_FORBID_BLOCKS.contains(&strip_ns(base))
}

/// Block-**entity** ids that hard-fail regardless of payload (command/structure
/// blocks). Spawner-family block entities fail only when they carry spawn NBT,
/// which the shared `forbidden_nbt` scan detects.
const HARD_FORBID_BE: &[&str] = &[
    "command_block",
    "chain_command_block",
    "repeating_command_block",
    "structure_block",
];

use crate::admit::diag::{DW_FORBIDDEN, DW_UNKNOWN_BLOCK, Diagnostic};
use crate::admit::structure::Structure;

/// One machine-readable audit finding (mirrors a [`Diagnostic`] in JSON form).
#[derive(Debug, Clone, Serialize, serde::Deserialize)]
pub struct Finding {
    pub code: &'static str,
    pub severity: &'static str,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pos: Option<[i32; 3]>,
}

/// The audit report: a machine-readable verdict over one asset.
#[derive(Debug, Clone, Serialize)]
pub struct AuditReport {
    /// `"pass"` when no error-severity finding fired, else `"fail"`.
    pub verdict: &'static str,
    /// The asset id / path label (set by the caller).
    pub asset: String,
    pub size: [i32; 3],
    pub block_count: usize,
    /// Every distinct palette block name (sorted), for reviewer visibility.
    pub palette: Vec<String>,
    /// Count of hard-forbidden hits.
    pub forbidden: usize,
    /// Count of palette block states the pinned Minecraft version does not
    /// have **in a template that claims the pin** (no datafix will run, so
    /// they load as air).
    pub unknown_blocks: usize,
    /// Count of palette block states the pin does not have in a **pre-pin**
    /// template: the game's DataFixerUpper is expected to migrate them on
    /// load (`DW0734`, a warning — see `delvec::schem::blocks`).
    pub pre_pin_unknown: usize,
    /// Count of palette entries omitting a shape-carrying property (`DW0735`):
    /// a wall/fence/pane/vine whose connection properties are unwritten loads
    /// as an isolated post, silently.
    pub underspecified: usize,
    /// **Stairs examined** by the `stair-shape` rule (`DW0801`) — its binding
    /// count. Zero means this piece has no stairs and the rule said nothing
    /// about it, which is a different fact from "the rule holds here".
    pub stairs_examined: usize,
    /// **Fluid cells examined** by the `fluid-contained` rule (`DW0800`) — its
    /// binding count, over the fluid that runs (`water`/`lava` blocks).
    pub fluid_cells_examined: usize,
    /// Cells written `waterlogged=true`: wet, measured not to spread, and so
    /// under no containment obligation.
    pub fluid_held_cells: usize,
    /// Run directions that leave the piece's own outer face, where these bytes
    /// decide nothing. Counted, never judged.
    pub fluid_at_edge: usize,
    /// **What the entity judge examined** (spec-0111 §3.1): the template's
    /// entities, how many are item holders, and how many were refused —
    /// `DW0730` for a kind that is not an item holder, `DW1036` for an
    /// owned key on a holder. Always present, a zero included.
    pub entities: crate::admit::entities::EntityBinding,
    /// **What `DW1047` judged over the piece's own blocks** (spec-0146 §4):
    /// its binding line, always present, zeroes included. The whole piece is
    /// judged, never a tile.
    pub signal: String,
    pub findings: Vec<Finding>,
    /// **What the spatial contract's second door did** — always present, in
    /// every arm, including the arms where it judged nothing.
    ///
    /// A report that simply omitted a contract verdict said the same thing for a
    /// piece that passed the contract, a piece that declares none, a piece whose
    /// metadata does not parse, and a tile-set manifest the door skipped
    /// outright. Four different facts, one silence, and the silence read as the
    /// first. `state` is which one; the counts beside it are what was examined
    /// (see [`crate::admit::spatial::DoorBinding`]).
    pub contract: crate::admit::spatial::DoorBinding,
    /// **What the waterline check did** (`DW0887`) — always present, including
    /// the run that found nothing to check.
    ///
    /// The same four-facts-one-silence argument as `contract` above, and the
    /// same defect measured: this code was written to bind "wherever a prefab
    /// document and its `.nbt` are read together", and the only door that ran it
    /// was the whole-library sweep. Nothing in any gate hands this command a
    /// library directory — the admission procedure and the content repository's
    /// palette job both walk the pieces one file at a time — so a fiction
    /// planted in a document passed 39 audits of 39 with the code appearing zero
    /// times. `waterline_declarations` is the denominator, `waterline_refused`
    /// the numerator, and both are stated on every run.
    pub waterline: WaterlineBinding,
    /// **What the byte-claim check did** (`DW0888`) — always present, including
    /// the run that found nothing to hold.
    ///
    /// The waterline was one member of a class nothing else in this document was
    /// held to: how big the templates are, which game version they carry, where
    /// a body stands, where a named place is, what a trap's hardware is, and
    /// whether a declared socket is a way through anything. `examined` is the
    /// denominator over the whole class, `denied` the numerator, and `per_key`
    /// says which member of the class each came from.
    pub claims: ClaimReport,
    /// For a zone that ships as a tile set: what was audited, tile by tile.
    ///
    /// Absent — and omitted from the JSON entirely — for a single structure
    /// template, so an ordinary report is exactly the report it always was.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tiles: Option<Vec<TileAudit>>,
}

/// What `DW0887` examined in one audited asset, and what it found.
///
/// `state` says which of the four facts a silent report used to conflate:
/// `checked` (a declaration was read and held to the bytes), `undeclared` (the
/// document states no waterline, so there was nothing to hold), `no-document`
/// (there is no prefab document beside these bytes yet — an ingested piece is
/// audited before its metadata exists) and `unreadable` (a document or a
/// template this could not open, which is a red rather than a small number).
#[derive(Debug, Clone, Serialize, serde::Deserialize)]
pub struct WaterlineBinding {
    pub state: &'static str,
    /// Waterline declarations examined — 0 or 1 for one asset, and the
    /// denominator the numerator below is stated against.
    pub declarations: usize,
    /// Of those, the ones the bytes bear out.
    pub borne_out: usize,
    /// Of those, the ones they do not (`DW0887`).
    pub refused: usize,
    /// `.nbt` templates opened to answer it — a zone manifest opens every tile.
    pub nbt_opened: usize,
    /// The local y of the top authored `minecraft:water` block, or `None`.
    pub top_authored_water_y: Option<i32>,
}

impl WaterlineBinding {
    /// The state a report carries when the asset has no document beside it.
    pub fn no_document() -> WaterlineBinding {
        WaterlineBinding {
            state: "no-document",
            declarations: 0,
            borne_out: 0,
            refused: 0,
            nbt_opened: 0,
            top_authored_water_y: None,
        }
    }

    /// **The one line this check owes its reader**, printed whether it found
    /// anything or not.
    pub fn line(&self, asset: &str) -> String {
        format!(
            "waterline binding: {asset}: {state}; {d} declaration(s) examined, {ok} borne out \
             by the bytes, {bad} refused (DW0887); {opened} `.nbt` opened; top authored water \
             at {top}.",
            state = self.state,
            d = self.declarations,
            ok = self.borne_out,
            bad = self.refused,
            opened = self.nbt_opened,
            top = self.top_authored_water_y.map_or_else(
                || "no water in this piece".to_string(),
                |y| format!("local y={y}")
            ),
        )
    }

    /// Whether this binding refuses the asset.
    pub fn is_refusal(&self) -> bool {
        self.refused > 0 || self.state == "unreadable"
    }
}

/// What `DW0888` examined in one audited asset, and what it found.
#[derive(Debug, Clone, Default, Serialize)]
pub struct ClaimReport {
    /// Declarations of the class examined.
    pub examined: usize,
    /// Of those, the ones the bytes deny.
    pub denied: usize,
    /// Per key of the class: `[examined, denied]`. Every key appears, zeroes
    /// included, so a key nothing declared is a stated zero.
    pub per_key: BTreeMap<String, [usize; 2]>,
}

impl ClaimReport {
    /// The report row for a verdict the door computed.
    pub fn of(v: &crate::compiler::claims::ClaimVerdict) -> ClaimReport {
        ClaimReport {
            examined: v.binding.examined,
            denied: v.binding.refused,
            per_key: crate::compiler::claims::ClaimKey::ALL
                .iter()
                .map(|k| {
                    let (e, r) = v.binding.per_key.get(k.as_str()).copied().unwrap_or((0, 0));
                    (k.as_str().to_string(), [e, r])
                })
                .collect(),
        }
    }
}

/// One tile's contribution to a zone-level audit.
///
/// The bytes are audited per tile because per tile is where the bytes are; the
/// verdict is the zone's because a zone is what a player walks into. Listing
/// the tiles is what keeps that honest: a reader can see how many files the
/// verdict covers, and a zone audited from two tiles when its manifest declares
/// three is visible rather than implied.
#[derive(Debug, Clone, Serialize)]
pub struct TileAudit {
    /// The tile's `.nbt` filename.
    pub file: String,
    /// Its origin in zone coordinates.
    pub offset: [i32; 3],
    /// Its extent.
    pub size: [i32; 3],
    /// How many blocks it carries.
    pub block_count: usize,
    /// Its own verdict.
    pub verdict: &'static str,
}

impl AuditReport {
    pub fn is_pass(&self) -> bool {
        self.verdict == "pass"
    }

    /// **Record what the waterline check did**, in the report and in the
    /// verdict — the same argument as [`AuditReport::record_contract_door`]: a
    /// saved report that says `"pass"` about a piece the tool refused is the
    /// artifact disagreeing with the exit code.
    pub fn record_waterline(&mut self, binding: WaterlineBinding, finding: Option<&Diagnostic>) {
        if let Some(d) = finding {
            self.findings.push(to_finding(d));
        }
        if binding.is_refusal() {
            self.verdict = "fail";
        }
        self.waterline = binding;
    }

    /// **Record what the byte-claim check did**, in the report and in the
    /// verdict — the same argument as [`AuditReport::record_waterline`]: a saved
    /// report that says `"pass"` about a piece the tool refused is the artifact
    /// disagreeing with the exit code.
    pub fn record_claims(
        &mut self,
        verdict: &crate::compiler::claims::ClaimVerdict,
        findings: &[Diagnostic],
    ) {
        self.findings.extend(findings.iter().map(to_finding));
        if verdict.binding.is_refusal() || findings.iter().any(Diagnostic::is_error) {
            self.verdict = "fail";
        }
        self.claims = ClaimReport::of(verdict);
    }

    /// **Record what the second door did**, in the report and in the verdict.
    ///
    /// The verdict moves because the report is the artifact a reviewer keeps and
    /// a script reads, and a saved report that says `"pass"` about a piece the
    /// tool refused is the artifact disagreeing with the exit code — which is
    /// the "response nobody reads" shape one layer out. The door's own lines
    /// join `findings` for the same reason.
    pub fn record_contract_door(&mut self, door: &crate::admit::spatial::Door) {
        self.contract = door.binding().clone();
        let diags = door.diagnostics();
        self.findings.extend(diags.iter().map(to_finding));
        if diags.iter().any(Diagnostic::is_error) || door.is_refusal() {
            self.verdict = "fail";
        }
    }

    /// Canonical pretty JSON + trailing newline (the machine-readable report).
    pub fn to_json(&self) -> String {
        let mut s = serde_json::to_string_pretty(self).expect("report serializes");
        s.push('\n');
        s
    }
}

fn to_finding(d: &Diagnostic) -> Finding {
    Finding {
        code: d.code,
        severity: if d.is_error() { "error" } else { "warning" },
        message: d.message.clone(),
        pos: d.pos,
    }
}

/// **Audit a parsed structure**: its palette, and what the world will settle
/// its blocks into.
///
/// The two halves are separate functions because a TILE SET runs them at
/// different scales — the palette per tile, the settling rules over the
/// assembled zone. Both settling rules read a cell's neighbours, and a seam
/// between two tiles is packaging rather than geometry. Everything holding a
/// `Structure` gets both halves by calling this.
pub fn audit(asset: &str, s: &Structure) -> (AuditReport, Vec<Diagnostic>) {
    let (mut report, mut diags) = audit_palette(asset, s);
    let grid = crate::admit::spatial::grid(s);
    signal_in(&mut report, &mut diags, &grid);
    fold_in(
        &mut report,
        &mut diags,
        crate::admit::settling::judge(&grid),
    );
    (report, diags)
}

/// `DW1047` over the piece's own blocks (`compiler::signal::at_door`): its
/// binding line always, its refusal when it has one.
fn signal_in(
    report: &mut AuditReport,
    diags: &mut Vec<Diagnostic>,
    grid: &crate::grammar::model::VoxelModel,
) {
    let (binding, refused) = crate::compiler::signal::at_door(grid);
    report.signal = binding.line();
    if let Some(f) = refused {
        diags.push(Diagnostic::error(f.code.id(), f.message));
    }
}

/// Fold a settling verdict into a report: its counts always, its diagnostics
/// when it has any.
fn fold_in(
    report: &mut AuditReport,
    diags: &mut Vec<Diagnostic>,
    settling: crate::admit::settling::Settling,
) {
    report.stairs_examined = settling.stairs_examined;
    report.fluid_cells_examined = settling.fluid_cells_examined;
    report.fluid_held_cells = settling.fluid_held_cells;
    report.fluid_at_edge = settling.fluid_at_edge;
    diags.extend(settling.diagnostics);
    if diags.iter().any(|d| d.is_error()) {
        report.verdict = "fail";
    }
    report.findings = diags.iter().map(to_finding).collect();
}

/// The palette half: every rule that judges one block state at a time.
fn audit_palette(asset: &str, s: &Structure) -> (AuditReport, Vec<Diagnostic>) {
    let mut diags: Vec<Diagnostic> = Vec::new();
    let mut forbidden = 0usize;
    let mut unknown_blocks = 0usize;
    let mut pre_pin_unknown = 0usize;
    let mut underspecified = 0usize;
    let registry = crate::schem::blocks::BlockRegistry::v1_21_11();

    // Each palette-level finding is reported once per palette entry, at the
    // first cell that uses it (deterministic: blocks are in file order).
    // --- Hard-forbid: block-level (command/structure blocks). ---
    let mut forbid_block_reported = vec![false; s.palette.len()];
    // --- Spelling: a palette entry the pinned game does not have. ---
    let mut unknown_reported = vec![false; s.palette.len()];
    // --- Shape: a palette entry omitting a multipart property. ---
    let mut shape_reported = vec![false; s.palette.len()];
    // --- Sculk: a palette entry whose state is not at rest. ---
    let mut sculk_reported = vec![false; s.palette.len()];

    for b in &s.blocks {
        let entry = &s.palette[b.state as usize];
        let local = strip_ns(&entry.name);

        // 1. hard-forbidden block name.
        if hard_forbidden_block(local) && !forbid_block_reported[b.state as usize] {
            forbid_block_reported[b.state as usize] = true;
            forbidden += 1;
            diags.push(
                Diagnostic::error(
                    DW_FORBIDDEN,
                    format!(
                        "forbidden block `{}` — a code-injection vector (command/structure/jigsaw \
                         block). Remove it from the prefab; this is hard-forbidden with no \
                         exemption (ADR-0003 vanilla-first)",
                        entry.name
                    ),
                )
                .at(b.pos),
            );
        }

        // 2. block-entity checks (id + recursive NBT scan). These are per-cell,
        //    not per-palette, since the payload varies by position.
        if let Some(Nbt::Compound(data)) = &b.nbt
            && let Some(reason) = forbidden_be(data)
        {
            forbidden += 1;
            diags.push(
                Diagnostic::error(
                    DW_FORBIDDEN,
                    format!(
                        "forbidden block entity: {reason} — a code-injection vector (NBT-bearing \
                         spawner or embedded `Command`). Strip it from the prefab; hard-forbidden \
                         with no exemption"
                    ),
                )
                .at(b.pos),
            );
        }

        // 3. the block has to EXIST — judged against the pin AND the file's
        //    own DataVersion. `minecraft:chain`, renamed `iron_chain` in
        //    1.21.11, is in a shipped prefab; a structure template loads it as AIR, so the piece admits
        //    clean, ships, and is quietly missing whatever the block was for.
        //    But the game DATAFIXES every structure it loads against the
        //    file's DataVersion: the same `minecraft:chain` in a template that
        //    pre-dates the pin is renamed on load and is NOT a defect —
        //    `hero-temple-ruin-arch.nbt` (DataVersion 2975) is the shipped
        //    proof, and refusing it was a measured false positive. The rule
        //    lives in `BlockRegistry::judge_at`, not here.
        if !unknown_reported[b.state as usize] {
            match registry.judge_at(&entry.name, &entry.properties, s.data_version) {
                StateJudgement::Valid => {}
                StateJudgement::InvalidAtPin(e) => {
                    unknown_reported[b.state as usize] = true;
                    unknown_blocks += 1;
                    diags.push(
                        Diagnostic::error(
                            DW_UNKNOWN_BLOCK,
                            format!(
                                "{e} — the template claims DataVersion {}, so no datafix \
                                 will run on it",
                                s.data_version
                            ),
                        )
                        .at(b.pos),
                    );
                }
                // A pre-pin id the pin lacks and no derived rename reaches is a
                // dead id: nothing says what the game loads, so it is judged
                // as written, which refuses it — the direction that stays
                // sound, since an id no fixer maps loads as air.
                StateJudgement::PrePin(e)
                    if registry.loaded_id_at(&entry.name, s.data_version)
                        == LoadedId::Unresolved =>
                {
                    unknown_reported[b.state as usize] = true;
                    unknown_blocks += 1;
                    diags.push(
                        Diagnostic::error(
                            DW_UNKNOWN_BLOCK,
                            format!(
                                "{e} — the template's DataVersion {} pre-dates the pin, but no \
                                 rename in the derived table reaches `{}`, so nothing says what \
                                 the game loads there and a dead id loads as air",
                                s.data_version, entry.name
                            ),
                        )
                        .at(b.pos),
                    );
                }
                StateJudgement::PrePin(e) => {
                    unknown_reported[b.state as usize] = true;
                    pre_pin_unknown += 1;
                    // WHICH id the fixer produces is derived, not left to the
                    // reader, so the warning names the block that will be
                    // there rather than only the one that will not.
                    let resolution = match registry.loaded_id_at(&entry.name, s.data_version) {
                        LoadedId::Renamed { to, valid_through } => format!(
                            ", and the derived rename table maps it to `{to}` (the old id's \
                             last DataVersion is {valid_through})"
                        ),
                        LoadedId::AsWritten | LoadedId::Unresolved => String::new(),
                    };
                    diags.push(
                        Diagnostic::warning(
                            DW_STATE_PRE_PIN,
                            format!(
                                "{e}; the template's DataVersion {} pre-dates the pin \
                                 ({}){resolution}, so load-time datafixing is expected to \
                                 migrate this state — verify in-game that it does, because \
                                 an id no fixer maps (a typo) still loads as air",
                                s.data_version,
                                crate::schem::blocks::PIN_DATA_VERSION
                            ),
                        )
                        .at(b.pos),
                    );
                }
            }
        }

        // 3b. a valid state must WRITE its shape-carrying properties. A
        //     `variants` property it omits renders the block's complete
        //     default model — benign, the default is what the author meant.
        //     A `multipart` property it omits removes assembled geometry:
        //     `cobblestone_wall` with none written is an isolated post where
        //     the author drew a wall, and nothing downstream can tell. The
        //     class is derived from the game's own blockstate definitions
        //     (`BlockRegistry::shape_carrying`), never a hand-kept id list.
        if !shape_reported[b.state as usize] && !unknown_reported[b.state as usize] {
            let omitted = registry.omitted_shape_carrying(&entry.name, &entry.properties);
            if !omitted.is_empty() {
                shape_reported[b.state as usize] = true;
                underspecified += 1;
                diags.push(
                    Diagnostic::error(
                        DW_SHAPE_OMITTED,
                        format!(
                            "`{}` omits its shape-carrying propert{} {} — these assemble \
                             the block's model (multipart), so the omitted default drops \
                             geometry: the block places as an isolated post/patch instead \
                             of connecting. Write the connection state the design means",
                            entry.name,
                            if omitted.len() == 1 { "y" } else { "ies" },
                            omitted.join(", "),
                        ),
                    )
                    .at(b.pos),
                );
            }
        }

        // 3c. the sculk family enters at rest (spec-0100 §3.2, §3.3): the one
        //     rest rule (`delvewright_dsl::blocks::sculk_rest`), judged here over
        //     the palette state AND this cell's block-entity fields, which vary
        //     by cell — so a state fault is reported once per palette entry and
        //     an NBT fault once per cell.
        if !unknown_reported[b.state as usize] {
            let state = palette_state_string(entry);
            let nbt = b.nbt.as_ref().and_then(Nbt::as_compound).map(sculk_nbt);
            if let Err(fault) = delvewright_dsl::blocks::sculk_rest(&state, nbt.as_ref()) {
                let by_nbt = delvewright_dsl::blocks::sculk_rest(&state, None).is_ok();
                if by_nbt || !sculk_reported[b.state as usize] {
                    if !by_nbt {
                        sculk_reported[b.state as usize] = true;
                    }
                    diags.push(Diagnostic::error(fault.code().id(), fault.to_string()).at(b.pos));
                }
            }
        }
    }

    // --- Entities (spec-0111 §3.1): item holders saying what they look like,
    // and nothing else. ---
    let (entities, entity_diags) = crate::admit::entities::judge(&s.entities);
    diags.extend(entity_diags);

    let verdict = if diags.iter().any(|d| d.is_error()) {
        "fail"
    } else {
        "pass"
    };
    let report = AuditReport {
        verdict,
        asset: asset.to_string(),
        size: s.size,
        block_count: s.blocks.len(),
        palette: s.block_names().into_iter().collect(),
        forbidden,
        unknown_blocks,
        pre_pin_unknown,
        underspecified,
        stairs_examined: 0,
        fluid_cells_examined: 0,
        fluid_held_cells: 0,
        fluid_at_edge: 0,
        entities,
        signal: String::new(),
        findings: diags.iter().map(to_finding).collect(),
        contract: crate::admit::spatial::DoorBinding::default(),
        waterline: WaterlineBinding::no_document(),
        claims: ClaimReport::default(),
        tiles: None,
    };
    (report, diags)
}

/// Audit a zone that ships as a tile set: every tile's bytes, one zone verdict.
///
/// `tiles` are the manifest's parts paired with the structures they name, in
/// manifest order. Every finding's position is rebased into **zone**
/// coordinates before it is reported — a forbidden block at `3,2,1` of tile
/// `x0y0z1` is a cell no author can find in a design they wrote in zone
/// coordinates, and a diagnostic nobody can act on is a diagnostic that does
/// not exist.
///
/// The verdict is the zone's: it passes only if every tile passes. A tile is a
/// packaging unit and never a unit of judgement, so there is deliberately no
/// way to admit a zone whose second tile failed.
pub fn audit_tile_set(
    asset: &str,
    zone_size: [i32; 3],
    tiles: &[(TilePart, Structure)],
) -> (AuditReport, Vec<Diagnostic>) {
    let mut all_diags: Vec<Diagnostic> = Vec::new();
    let mut audits: Vec<TileAudit> = Vec::with_capacity(tiles.len());
    let mut palette: BTreeSet<String> = BTreeSet::new();
    let (mut block_count, mut forbidden, mut unknown_blocks) = (0, 0, 0);
    let (mut pre_pin_unknown, mut underspecified) = (0, 0);
    let mut entities = crate::admit::entities::EntityBinding::default();

    for (part, structure) in tiles {
        let (rep, diags) = audit_palette(&part.file, structure);
        entities.examined += rep.entities.examined;
        entities.holders += rep.entities.holders;
        entities.not_holders += rep.entities.not_holders;
        entities.owned_keys += rep.entities.owned_keys;
        block_count += rep.block_count;
        forbidden += rep.forbidden;
        unknown_blocks += rep.unknown_blocks;
        pre_pin_unknown += rep.pre_pin_unknown;
        underspecified += rep.underspecified;
        palette.extend(rep.palette.iter().cloned());
        audits.push(TileAudit {
            file: part.file.clone(),
            offset: part.offset,
            size: part.size,
            block_count: rep.block_count,
            verdict: rep.verdict,
        });
        all_diags.extend(diags.into_iter().map(|mut d| {
            if let Some(p) = d.pos {
                d.pos = Some([
                    p[0] + part.offset[0],
                    p[1] + part.offset[1],
                    p[2] + part.offset[2],
                ]);
            }
            d
        }));
    }

    // The settling rules read neighbours, so they judge the ASSEMBLED zone and
    // never a tile: a channel or a stair run that crosses a seam is one piece
    // of geometry that happens to be packaged in two files.
    let zone = crate::admit::settling::zone_grid(zone_size, tiles);
    let settling = crate::admit::settling::judge(&zone);
    all_diags.extend(settling.diagnostics);
    // `DW1047` over the assembled zone, for the same reason: a pair across a
    // seam is a pair in the piece.
    let (signal, refused) = crate::compiler::signal::at_door(&zone);
    if let Some(f) = refused {
        all_diags.push(Diagnostic::error(f.code.id(), f.message));
    }

    let verdict = if all_diags.iter().any(|d| d.is_error()) {
        "fail"
    } else {
        "pass"
    };
    let report = AuditReport {
        verdict,
        asset: asset.to_string(),
        size: zone_size,
        block_count,
        palette: palette.into_iter().collect(),
        forbidden,
        unknown_blocks,
        pre_pin_unknown,
        underspecified,
        stairs_examined: settling.stairs_examined,
        fluid_cells_examined: settling.fluid_cells_examined,
        fluid_held_cells: settling.fluid_held_cells,
        fluid_at_edge: settling.fluid_at_edge,
        entities,
        signal: signal.line(),
        findings: all_diags.iter().map(to_finding).collect(),
        contract: crate::admit::spatial::DoorBinding::default(),
        waterline: WaterlineBinding::no_document(),
        claims: ClaimReport::default(),
        tiles: Some(audits),
    };
    (report, all_diags)
}

/// A palette entry as the block state string every rule over a state reads:
/// `name[k=v,…]`, properties in key order.
fn palette_state_string(entry: &crate::admit::structure::PaletteEntry) -> String {
    if entry.properties.is_empty() {
        return entry.name.clone();
    }
    let props: Vec<String> = entry
        .properties
        .iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect();
    format!("{}[{}]", entry.name, props.join(","))
}

/// The block-entity fields the sculk rest rule reads (spec-0100 §2.2, §2.4,
/// §2.5), out of one cell's NBT: a pending `listener.event`,
/// `last_vibration_frequency`, `warning_level`, and the number of `cursors`.
/// A field the NBT does not carry is its rest value.
pub fn sculk_nbt(data: &BTreeMap<String, Nbt>) -> delvewright_dsl::blocks::SculkNbt {
    delvewright_dsl::blocks::SculkNbt {
        listener_event: data
            .get("listener")
            .and_then(Nbt::as_compound)
            .is_some_and(|l| l.contains_key("event")),
        last_vibration_frequency: data
            .get("last_vibration_frequency")
            .and_then(Nbt::as_i32)
            .map_or(0, i64::from),
        warning_level: data
            .get("warning_level")
            .and_then(Nbt::as_i32)
            .map_or(0, i64::from),
        cursors: data
            .get("cursors")
            .and_then(Nbt::as_list)
            .map_or(0, <[Nbt]>::len),
    }
}

/// A block entity's own forbidden reason: a forbidden `id`, or an embedded
/// command / spawner definition anywhere in its NBT. Reuses the schem crate's
/// recursive scan so the audit and the conversion strip agree.
fn forbidden_be(data: &BTreeMap<String, Nbt>) -> Option<String> {
    if let Some(id) = data.get("id").and_then(Nbt::as_str)
        && HARD_FORBID_BE.contains(&strip_ns(id))
    {
        return Some(format!("id `{id}`"));
    }
    forbidden_nbt(data).map(|reason| reason.to_string())
}
