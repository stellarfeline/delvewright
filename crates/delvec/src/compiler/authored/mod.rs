//! **Content a campaign writes in the game's own form** (spec-0144, under
//! ADR-0041): what the engine refuses of it, and the classes a write is judged
//! by.
//!
//! The codes here are shared by every door authored content comes through —
//! a stack's `components` ([`components`]) today — so one rule has one code
//! whichever door raised it.

use delvewright_dsl::{DwCode, ExitTier};

pub mod components;

delvewright_dsl::dw_code! {
    /// `DW1148` (spec-0144 §10): an id in authored content, in `run` or in
    /// `components` that no pinned registry holds and the campaign does not
    /// ship. The component arm: a `components` key that is not a component of
    /// the pinned `data_component_type` registry.
    pub const DW_AUTHORED_ID_UNKNOWN: DwCode = DwCode::new("DW1148", ExitTier::Build);
}

delvewright_dsl::dw_code! {
    /// `DW1149` (spec-0144 §10): an authored write that reaches the proof
    /// model — a clause, an enchantment effect, an advancement reward or a
    /// stack component whose class is `space`, `bodies`, `holdings`, `harm` or
    /// `any`. The component arm: a `components` key whose class in
    /// `data/item-components-1.21.11.tsv` is not `none`, or that no row
    /// classes.
    pub const DW_AUTHORED_WRITE_REACHES_PROOFS: DwCode = DwCode::new("DW1149", ExitTier::Build);
}

/// **What an authored write can change** (spec-0144 §5.2): the classes every
/// table of authored content gives its rows. `Any` is the class of whatever
/// no row reaches, so a table is total by construction and an unmeasured
/// entry is never read as harmless.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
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
