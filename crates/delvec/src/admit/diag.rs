//! Diagnostics for `delvec prefab`, mirroring the compiler / schem `DWxxxx`,
//! one-JSON-object-per-line convention (spec-0002). spec-0007 owns the `DW07xx`
//! range; schem holds `DW0700..DW0702` + `DW0710`, render holds `DW072x`, so the
//! admission half takes **`DW073x..DW076x`**:
//!
//! | Code | Meaning |
//! | --- | --- |
//! | `DW0730` | audit: a template entity's kind is not an item holder (spec-0111). |
//! | `DW0731` | audit: a hard-forbidden code-injection vector (command/structure block, NBT-bearing spawner, or embedded `Command`). |
//! | `DW0732` | input error (unreadable/unparseable `.nbt` or metadata/JSON). |
//! | `DW0733` | audit: a palette block state does not exist in the pinned Minecraft version, in a template claiming the pin's `DataVersion` (or later) — no datafix runs, the block loads as air. |
//! | `DW0734` | audit (warning, defined in `delvec::schem::blocks`): a pre-pin template carries a state the pin does not know; load-time datafixing is expected to migrate it. |
//! | `DW0735` | audit (defined in `delvec::schem::blocks`): a palette entry omits a shape-carrying (multipart) property, so it places disconnected. |
//! | `DW0739` | a whole-piece command was handed ONE TILE of a tiled zone. |
//! | `DW0740` | catalog card: schema/field validation failure. |
//! | `DW0741` | catalog card: license not in the ADR-0013 allowlist (NC/ND/unknown reject). |
//! | `DW0750` | admission tooling (socket/anchor/lighting) failure. |
//! | `DW0752` | lighting probe: the probe bound to ZERO player-reachable roofed cells. |
//! | `DW0753` | `--write` cannot establish provenance: there is no prefab metadata to edit. |
//! | `DW0760` | gallery emission / curation failure. |
//! | `DW1036` | audit: a template's item holder carries a key the engine owns (spec-0111). |
//!
//! plus the spatial contract's second door, in the `DW078x` block spec-0036
//! owns: `DW0782` (the contract disagrees with the blocks) and `DW0783` (the
//! door did not judge this piece, and what it therefore did not examine).
//!
//! Diagnostics go to **stderr** so stdout stays reserved for machine-readable
//! reports (audit report, curation report, palette dumps).

use serde::Serialize;

delvewright_dsl::dw_code! {
    /// (spec-0111 §3.1) A template entity is not an item holder.
    pub const DW_NOT_HOLDER: &str = bare("DW0730", Kind::Validity);
}
delvewright_dsl::dw_code! {
    pub const DW_FORBIDDEN: &str = bare("DW0731", Kind::Danger);
}
delvewright_dsl::dw_code! {
    /// (spec-0111 §6.2) A piece's item holder carries a key the engine owns —
    /// the item, a lock flag, the drop chance, the slot locks, the tags or the
    /// identity — rather than only what the holder looks like.
    pub const DW_HOLDER_OWNED: &str = bare("DW1036", Kind::Validity);
}
delvewright_dsl::dw_code! {
    pub const DW_INPUT: &str = bare("DW0732", Kind::Validity);
}
delvewright_dsl::dw_code! {
    pub const DW_UNKNOWN_BLOCK: &str = bare("DW0733", Kind::Validity);
}
delvewright_dsl::dw_code! {
    pub const DW_FRAGMENT: &str = bare("DW0739", Kind::Validity);
}
delvewright_dsl::dw_code! {
    pub const DW_CATALOG: &str = bare("DW0740", Kind::Validity);
}
pub const DW_LICENSE: &str = delvewright_dsl::codes::LICENSE_REFUSED.id();
delvewright_dsl::dw_code! {
    pub const DW_TOOLING: &str = bare("DW0750", Kind::Engine);
}
delvewright_dsl::dw_code! {
    /// A note an admission step prints and acts on: a resolved jigsaw marker, a
    /// catalog card that is absent, a skeleton made for a piece with no sibling
    /// metadata (a warning). A step that cannot run refuses under `DW0750`.
    pub const DW_TOOLING_NOTE: &str = bare("DW1185", Kind::Report(Intent::None));
}
delvewright_dsl::dw_code! {
    pub const DW_UNBOUND: &str = bare("DW0752", Kind::Engine);
}
delvewright_dsl::dw_code! {
    pub const DW_NO_PROVENANCE: &str = bare("DW0753", Kind::Validity);
}
delvewright_dsl::dw_code! {
    pub const DW_GALLERY: &str = bare("DW0760", Kind::Engine);
}
delvewright_dsl::dw_code! {
    /// A piece's declared spatial contract disagrees with its own blocks
    /// (spec-0036 §2). The second door onto the one checker; the first is
    /// `delvec grammar expand`.
    pub const DW_CONTRACT: &str = bare("DW0782", Kind::Validity);
}
delvewright_dsl::dw_code! {
    /// A line of the spatial contract's second door that judges nothing wrong: the
    /// enumeration and findings it prints for a judged piece, and the binding line that
    /// states what it examined (a warning). A failed obligation refuses under `DW0782`.
    pub const DW_CONTRACT_NOTE: &str = bare("DW1186", Kind::Report(Intent::None));
}
delvewright_dsl::dw_code! {
    /// **The second door did not judge these bytes**, with what it did not examine.
    ///
    /// One rule — *this audit reports no contract verdict over this piece* — at two
    /// severities, because the same fact is a statement or a refusal depending on
    /// whether the door was entitled to stay shut. A warning where the declaration
    /// document legitimately declares no contract (or does not exist yet); an error
    /// where the door COULD NOT judge: the document does not parse, or it declares
    /// no contract while its own anchors carry the `resolves_to` only a contract can
    /// have produced.
    ///
    /// Split from `DW0782` on purpose. That code means "the contract and the blocks
    /// disagree", which is a fact about a piece that HAS a contract; a piece nothing
    /// was asked about is a different rule and needs a different name, or the
    /// silence keeps reading as the pass.
    pub const DW_UNJUDGED: &str = bare("DW0783", Kind::Validity);
}
delvewright_dsl::dw_code! {
    /// **The second door examined nothing here, and says so with the count**: the
    /// declaration document declares no `spatial_contract`, or there is no document
    /// beside the bytes (a warning). A door that could not judge — the document does
    /// not parse, or it declares no contract while its anchors carry a resolved one —
    /// refuses under `DW0783`.
    pub const DW_UNJUDGED_NOTE: &str = bare("DW1187", Kind::Report(Intent::None));
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Warning,
    Error,
}

/// One diagnostic. `pos` is a local block position when the diagnostic is about a
/// specific cell (e.g. a forbidden block in a prefab).
#[derive(Debug, Clone, Serialize)]
pub struct Diagnostic {
    pub code: &'static str,
    pub severity: Severity,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pos: Option<[i32; 3]>,
}

impl Diagnostic {
    /// A finding under `code`: it refuses unless the code's kind is `Report`
    /// (spec-0151 §7), the kind its declaration states.
    ///
    /// # Panics
    /// When no declaration spells `code`.
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        let kind = delvewright_dsl::diagnostic::kind_of(code)
            .unwrap_or_else(|| panic!("`{code}` is not a declared code"));
        Diagnostic {
            code,
            severity: if kind.refuses() {
                Severity::Error
            } else {
                Severity::Warning
            },
            message: message.into(),
            pos: None,
        }
    }

    pub fn at(mut self, pos: [i32; 3]) -> Self {
        self.pos = Some(pos);
        self
    }

    pub fn is_error(&self) -> bool {
        self.severity == Severity::Error
    }

    /// Print to stderr, honoring `--json` (one JSON object per line).
    pub fn print(&self, json: bool) {
        if json {
            eprintln!("{}", serde_json::to_string(self).unwrap());
        } else {
            let sev = match self.severity {
                Severity::Warning => "warning",
                Severity::Error => "error",
            };
            let pos = self
                .pos
                .map(|p| format!(" at {},{},{}", p[0], p[1], p[2]))
                .unwrap_or_default();
            eprintln!("{} [{sev}] {}{pos}", self.code, self.message);
        }
    }
}
