//! **Content a campaign writes in the game's own form** (spec-0144, under
//! ADR-0041): what the engine refuses of it, and the classes a write is judged
//! by.
//!
//! The codes here are shared by every door authored content comes through —
//! a stack's `components` ([`components`]) and a campaign's `content/`
//! directory ([`content`], its names [`names`] and its functions
//! [`function`]) — so one rule has one code whichever door raised it.
//!
//! A write clause of the four facts is read once ([`reading`], over the form
//! table [`forms`]), dated by when its line runs ([`certainty`]) and aimed by
//! whom its selector reaches ([`selector`]), and judged by its fact's own file:
//! [`space`], [`bodies`], [`holdings`], [`harm`] (spec-0148 §2).

use delvewright_dsl::{DwCode, ExitTier};

pub mod bodies;
pub mod certainty;
pub mod components;
pub mod content;
pub mod enchantment;
pub mod forms;
pub mod frames;
pub mod function;
pub mod harm;
pub mod holdings;
pub mod ledger;
pub mod names;
pub mod reading;
pub mod resources;
pub mod scope;
pub mod selector;
pub mod space;

delvewright_dsl::dw_code! {
    /// `DW1145` (spec-0144 §10): a file under `content/` that cannot ship — not
    /// at `content/<kind>/<path>.<ext>`, a kind not admitted, a path or an
    /// encoding the copy refuses, a symbolic link, JSON that does not parse.
    pub const DW_CONTENT_FILE_UNSHIPPABLE: DwCode = DwCode::new("DW1145", ExitTier::Build, Kind::Validity);
}

delvewright_dsl::dw_code! {
    /// `DW1146` (spec-0144 §10): a name in authored content that does not
    /// resolve — an opening `{{` with no close, a kind outside the table, an id
    /// that names nothing or a thing of another shape, a kind the file's
    /// format does not take.
    pub const DW_NAME_UNRESOLVED: DwCode = DwCode::new("DW1146", ExitTier::Build, Kind::Validity);
}

delvewright_dsl::dw_code! {
    /// `DW1147` (spec-0144 §10): an authored line the pinned command tree does
    /// not parse at the pinned function level — a line no level parses, or one
    /// through a node that asks a level above it.
    pub const DW_AUTHORED_LINE_INVALID: DwCode = DwCode::new("DW1147", ExitTier::Build, Kind::Validity);
}

delvewright_dsl::dw_code! {
    /// `DW1150` (spec-0144 §10): an authored write to the engine's own state —
    /// a `store` clause whose name is the engine's or is not a literal, an
    /// `engine` clause, a shipped path the emitter also writes, a
    /// `minecraft:custom_data` key under the engine's prefix on a stack.
    pub const DW_AUTHORED_ENGINE_STATE: DwCode = DwCode::new("DW1150", ExitTier::Build, Kind::Danger);
}

delvewright_dsl::dw_code! {
    /// `DW1151` (spec-0144 §10): an authored command that acts on the server.
    pub const DW_AUTHORED_SERVER: DwCode = DwCode::new("DW1151", ExitTier::Build, Kind::Danger);
}

/// The authored-content code a diagnostic's code string names.
pub fn code_of(id: &str) -> Option<DwCode> {
    [
        DW_CONTENT_FILE_UNSHIPPABLE,
        DW_NAME_UNRESOLVED,
        DW_AUTHORED_LINE_INVALID,
        DW_AUTHORED_ID_UNKNOWN,
        DW_AUTHORED_WRITE_REACHES_PROOFS,
        DW_AUTHORED_ENGINE_STATE,
        DW_AUTHORED_SERVER,
        harm::DW_HAZARD_NOTHING_HARMS,
        harm::DW_HARM_OUTSIDE_HAZARD,
        bodies::DW_AUTHORED_FORBIDDEN,
        space::DW_WRITE_AT_A_NUMBER,
        space::DW_WRITE_TOO_LARGE,
        frames::DW_FRAME_BINDS_NOTHING,
    ]
    .into_iter()
    .find(|c| c.id() == id)
}

delvewright_dsl::dw_code! {
    /// `DW1148` (spec-0144 §10): an id in authored content, in `run` or in
    /// `components` that no pinned registry holds and the campaign does not
    /// ship. The component arm: a `components` key that is not a component of
    /// the pinned `data_component_type` registry. The function arm: an id an
    /// argument names, held to its pinned registry or to the campaign's own,
    /// and a call or a function tag's value that names no authored function.
    pub const DW_AUTHORED_ID_UNKNOWN: DwCode = DwCode::new("DW1148", ExitTier::Build, Kind::Validity);
}

delvewright_dsl::dw_code! {
    /// `DW1149` (spec-0144 §10): an authored write that reaches the proof
    /// model — a clause, an enchantment effect, an advancement reward or a
    /// stack component whose class is `space`, `bodies`, `holdings`, `harm` or
    /// `any`. The component arm: a `components` key whose class in
    /// `data/item-components-1.21.11.tsv` is not `none`, or that no row
    /// classes. The function arm: a clause the command write table classes
    /// `space`, `bodies`, `holdings`, `harm` or `any`.
    pub const DW_AUTHORED_WRITE_REACHES_PROOFS: DwCode = DwCode::new("DW1149", ExitTier::Build, Kind::Validity);
}

/// **What an authored write can change** (spec-0144 §5.2): the classes every
/// table of authored content gives its rows. `Any` is the class of whatever
/// no row reaches, so a table is total by construction and an unmeasured
/// entry is never read as harmless.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum WriteClass {
    /// Nothing the proofs or the engine hold: what is shown, said, heard or
    /// drawn.
    None,
    /// One named store the engine and the content share by name.
    Store,
    /// Nothing itself; it runs a function.
    Call,
    /// The proof model's space.
    Space,
    /// The proof model's bodies.
    Bodies,
    /// The proof model's holdings.
    Holdings,
    /// The proof model's harm.
    Harm,
    /// A rule of the world the engine sets and its proofs read.
    Engine,
    /// The server and not the world.
    Server,
    /// Unknown: it may write every fact.
    Any,
}

impl WriteClass {
    /// The class a table row spells, or `None` for a word that is no class.
    pub fn parse(word: &str) -> Option<WriteClass> {
        Some(match word {
            "none" => WriteClass::None,
            "store" => WriteClass::Store,
            "call" => WriteClass::Call,
            "space" => WriteClass::Space,
            "bodies" => WriteClass::Bodies,
            "holdings" => WriteClass::Holdings,
            "harm" => WriteClass::Harm,
            "engine" => WriteClass::Engine,
            "server" => WriteClass::Server,
            "any" => WriteClass::Any,
            _ => return None,
        })
    }

    /// The word a table row and a diagnostic spell the class with.
    pub fn word(self) -> &'static str {
        match self {
            WriteClass::None => "none",
            WriteClass::Store => "store",
            WriteClass::Call => "call",
            WriteClass::Space => "space",
            WriteClass::Bodies => "bodies",
            WriteClass::Holdings => "holdings",
            WriteClass::Harm => "harm",
            WriteClass::Engine => "engine",
            WriteClass::Server => "server",
            WriteClass::Any => "any",
        }
    }
}
