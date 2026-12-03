//! **An enchantment of the campaign's own** (spec-0144 §6): its effects are
//! writes by a second door, classed by the same classes as a command line, in
//! `data/enchantment-effects-1.21.11.tsv`.
//!
//! - The table is complete over four pinned registries — the effect
//!   components, the entity effects, the location-based effects and the
//!   attributes the `attributes` component changes — and an entry with no row
//!   is `any` ([`class_of`]).
//! - A row whose fourth column names a registry *holds* entries of it and
//!   writes nothing itself: the entry is judged by what it holds — a component
//!   by each held effect (`/effects/<component>/<i>/effect`), `all_of` by each
//!   of its `effects`, `attributes` by the `attribute` each modifier changes.
//! - A class other than `none` and `call` is refused at the entry's pointer
//!   ([`refusal_code`]): `DW1149` for a fact of the proof model or `any`,
//!   naming the row or its absence. A `call` (`run_function`) names an
//!   authored function, or is `DW1148`.

use std::collections::BTreeMap;

use delvewright_dsl::DwCode;
use serde_json::Value;

use super::function::{Judge, location};
use super::{
    DW_AUTHORED_ENGINE_STATE, DW_AUTHORED_ID_UNKNOWN, DW_AUTHORED_SERVER,
    DW_AUTHORED_WRITE_REACHES_PROOFS, WriteClass,
};

/// The table's path, as a diagnostic names it.
pub const TABLE: &str = "crates/delvec/data/enchantment-effects-1.21.11.tsv";

/// The four registries the table is complete over, in the order its rows
/// read them.
pub const REGISTRIES: &[&str] = &[
    "attribute",
    "enchantment_effect_component_type",
    "enchantment_entity_effect_type",
    "enchantment_location_based_effect_type",
];

/// The registry an enchantment's `/effects` keys are held to.
pub const COMPONENTS: &str = "enchantment_effect_component_type";

/// One row of the table.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Row {
    /// Its class.
    pub class: WriteClass,
    /// The registry whose entries the entry's value holds, when it holds any.
    pub holds: Option<String>,
    /// Its 1-based line in the table.
    pub line: usize,
}

/// The table, by `(registry, id)`.
pub type Table = BTreeMap<(String, String), Row>;

/// Parse an enchantment-effect table: `#` lines are comments, every other line
/// is `<registry>\t<id>\t<class>\t<holds or ->`. `Err` names the first line
/// that is not, an entry given two rows, and a registry outside
/// [`REGISTRIES`].
pub fn parse_table(text: &str) -> Result<Table, String> {
    let mut out = Table::new();
    for (n, line) in text.lines().enumerate() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        let [registry, id, class, holds] = cols[..] else {
            return Err(format!("line {}: not four columns", n + 1));
        };
        for r in [registry, holds] {
            if r != "-" && !REGISTRIES.contains(&r) {
                return Err(format!(
                    "line {}: `{r}` is not a registry of the table",
                    n + 1
                ));
            }
        }
        if registry == "-" {
            return Err(format!("line {}: no registry", n + 1));
        }
        let class = WriteClass::parse(class)
            .ok_or_else(|| format!("line {}: `{class}` is no class", n + 1))?;
        let row = Row {
            class,
            holds: (holds != "-").then(|| holds.to_string()),
            line: n + 1,
        };
        if out
            .insert((registry.to_string(), id.to_string()), row)
            .is_some()
        {
            return Err(format!(
                "line {}: `{registry} {id}` has a second row",
                n + 1
            ));
        }
    }
    Ok(out)
}

/// The vendored table.
pub fn table() -> &'static Table {
    static ROWS: std::sync::LazyLock<Table> = std::sync::LazyLock::new(|| {
        parse_table(include_str!(
            "../../../data/enchantment-effects-1.21.11.tsv"
        ))
        .expect("the vendored enchantment-effect table parses")
    });
    &ROWS
}

/// The row of an entry, or `None` when no row reaches it (`any`).
pub fn class_of(registry: &str, id: &str) -> Option<&'static Row> {
    table().get(&(registry.to_string(), id.to_string()))
}

/// The counts the ledger states: entries classed by a row, over every entry of
/// the four registries.
pub fn coverage() -> (usize, usize) {
    let mut classed = 0;
    let mut total = 0;
    for r in REGISTRIES {
        let reg = crate::compiler::registry::pinned(r).expect("the effect registries are vendored");
        total += reg.len();
        classed += reg.iter().filter(|id| class_of(r, id).is_some()).count();
    }
    (classed, total)
}

/// The code a refused class takes, or `None` for a class that is admitted.
pub fn refusal_code(class: WriteClass) -> Option<DwCode> {
    match class {
        WriteClass::None | WriteClass::Call | WriteClass::Store => None,
        WriteClass::Engine => Some(DW_AUTHORED_ENGINE_STATE),
        WriteClass::Server => Some(DW_AUTHORED_SERVER),
        WriteClass::Space
        | WriteClass::Bodies
        | WriteClass::Holdings
        | WriteClass::Harm
        | WriteClass::Any => Some(DW_AUTHORED_WRITE_REACHES_PROOFS),
    }
}

/// One refusal of a JSON resource: its code, the pointer inside the file, and
/// what is refused with the repair.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Refusal {
    /// The code.
    pub code: DwCode,
    /// The JSON pointer inside the file.
    pub pointer: String,
    /// What is refused and the repair.
    pub message: String,
}

/// A JSON pointer segment for a key (RFC 6901: `~` and `/` escaped).
pub fn segment(k: &str) -> String {
    k.replace('~', "~0").replace('/', "~1")
}

/// What judging one enchantment counted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Counts {
    /// Effect entries judged (components, effects and attributes).
    pub entries: usize,
    /// Calls of the campaign's own functions.
    pub calls: usize,
}

/// **Judge an enchantment's `/effects`** (spec-0144 §6): every key a pinned
/// effect component, every held effect of its pinned registry, every
/// `attributes` modifier a pinned attribute (`DW1148`), and every entry of a
/// class the table admits.
pub fn effects(judge: &Judge<'_>, v: &Value, out: &mut Vec<Refusal>, counts: &mut Counts) {
    let Some(effects) = v.get("effects").and_then(Value::as_object) else {
        return;
    };
    for (key, value) in effects {
        let pointer = format!("/effects/{}", segment(key));
        entry(
            judge,
            COMPONENTS,
            key,
            value,
            (&pointer, &pointer),
            out,
            counts,
        );
    }
}

/// One entry of `registry`, named `raw`, its JSON `value`: the value's
/// pointer, and the pointer of the field that names the entry.
fn entry(
    judge: &Judge<'_>,
    registry: &str,
    raw: &str,
    value: &Value,
    (pointer, named_at): (&str, &str),
    out: &mut Vec<Refusal>,
    counts: &mut Counts,
) {
    counts.entries += 1;
    let id = location(raw);
    let pinned = crate::compiler::registry::pinned(registry).expect("an effect registry");
    if !pinned.contains(&id) {
        out.push(Refusal {
            code: DW_AUTHORED_ID_UNKNOWN,
            pointer: named_at.to_string(),
            message: format!(
                "`{raw}` is not an entry of the pinned 1.21.11 `{registry}` registry. Name one \
                 the game registers"
            ),
        });
        return;
    }
    let row = class_of(registry, &id);
    let class = row.map_or(WriteClass::Any, |r| r.class);
    if let Some(code) = refusal_code(class) {
        let why = match row {
            Some(r) => format!(
                "its row in `{TABLE}`, line {}, classes it `{}`",
                r.line,
                class.word()
            ),
            None => format!("no row of `{TABLE}` classes it, so it is `any`"),
        };
        out.push(Refusal {
            code,
            pointer: named_at.to_string(),
            message: format!(
                "the `{registry}` entry `{id}`: {why}. It {}, which the proof model holds, and \
                 the step that reads or bounds such a write has not landed. Remove it; an effect \
                 that only sounds, draws, tunes a blow or calls the campaign's own function is \
                 admitted",
                fact(class)
            ),
        });
        return;
    }
    if class == WriteClass::Call {
        let f = value.get("function").and_then(Value::as_str).unwrap_or("");
        if !f.is_empty() && judge.held(f, "function", false).is_ok() {
            counts.calls += 1;
        } else {
            out.push(Refusal {
                code: DW_AUTHORED_ID_UNKNOWN,
                pointer: format!("{pointer}/function"),
                message: format!(
                    "`{id}` calls `{f}`, and an effect calls only the campaign's own function: a \
                     file under `content/function/`, named `{{{{own:<path>}}}}` or `{}:<path>`",
                    judge.ns
                ),
            });
        }
    }
    let Some(holds) = row.and_then(|r| r.holds.as_deref()) else {
        return;
    };
    let items = |v: &Value| -> Vec<(usize, Value)> {
        v.as_array()
            .map(|a| a.iter().cloned().enumerate().collect())
            .unwrap_or_default()
    };
    if holds == "attribute" {
        for (i, m) in items(value) {
            if let Some(a) = m.get("attribute").and_then(Value::as_str) {
                let at = format!("{pointer}/{i}");
                entry(
                    judge,
                    holds,
                    a,
                    &m,
                    (&at, &format!("{at}/attribute")),
                    out,
                    counts,
                );
            }
        }
    } else if holds == registry {
        // `all_of`: each of its `effects` is an effect of the same registry.
        if let Some(list) = value.get("effects") {
            for (i, e) in items(list) {
                effect(
                    judge,
                    holds,
                    &e,
                    &format!("{pointer}/effects/{i}"),
                    out,
                    counts,
                );
            }
        }
    } else {
        // A component: each conditional effect's `effect`.
        for (i, c) in items(value) {
            if let Some(e) = c.get("effect") {
                effect(
                    judge,
                    holds,
                    e,
                    &format!("{pointer}/{i}/effect"),
                    out,
                    counts,
                );
            }
        }
    }
}

/// One effect object of `registry`, discriminated by its `type`.
fn effect(
    judge: &Judge<'_>,
    registry: &str,
    e: &Value,
    pointer: &str,
    out: &mut Vec<Refusal>,
    counts: &mut Counts,
) {
    if let Some(t) = e.get("type").and_then(Value::as_str) {
        entry(
            judge,
            registry,
            t,
            e,
            (pointer, &format!("{pointer}/type")),
            out,
            counts,
        );
    }
}

/// What a refused class writes, in words.
fn fact(class: WriteClass) -> &'static str {
    match class {
        WriteClass::Space => "writes the world's blocks (Space)",
        WriteClass::Bodies => "moves, makes or changes a body (Bodies)",
        WriteClass::Holdings => "changes what a player holds (Holdings)",
        WriteClass::Harm => "harms a body (Harm)",
        WriteClass::Engine => "writes a rule of the world the engine sets",
        WriteClass::Server => "acts on the server",
        _ => "may write any fact, since nothing measured says it does not",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The table is held to the registries** (spec-0144 §6, acceptance 5):
    /// every row names an entry of its pinned registry, every entry of the
    /// four resolves to a row or to `any`, a row that holds a registry holds
    /// one of the four, and the counts are printed with their denominator.
    #[test]
    fn the_table_is_held_to_the_registries() {
        let mut stray = Vec::new();
        for (registry, id) in table().keys() {
            let reg = crate::compiler::registry::pinned(registry).expect("a vendored registry");
            if !reg.contains(id) {
                stray.push(format!("{registry} {id}"));
            }
        }
        assert!(stray.is_empty(), "rows naming no entry: {stray:?}");
        let mut total = 0;
        for r in REGISTRIES {
            let reg = crate::compiler::registry::pinned(r).unwrap();
            let classed = reg.iter().filter(|id| class_of(r, id).is_some()).count();
            println!(
                "enchantment-effect table: `{r}` {} entries; {classed} classed by a row, {} left \
                 to `any`",
                reg.len(),
                reg.len() - classed
            );
            total += reg.len();
        }
        let (classed, all) = coverage();
        println!("enchantment-effect table: {classed}/{all} entries classed, the rest `any`");
        assert_eq!(all, total);
        assert_eq!(all, 31 + 15 + 16 + 35, "the pinned registries' sizes");
        assert_eq!(classed, 38, "the rows spec-0144 §6 enters");
        assert_eq!(classed, table().len(), "every row names an entry");
    }

    /// A row naming no entry is red; a word that is no class, an entry given
    /// two rows, and a registry outside the four do not parse.
    #[test]
    fn a_row_naming_nothing_is_red() {
        let planted = format!(
            "{}enchantment_entity_effect_type\tminecraft:not_an_effect\tnone\t-\n",
            include_str!("../../../data/enchantment-effects-1.21.11.tsv")
        );
        let t = parse_table(&planted).unwrap();
        let stray: Vec<_> = t
            .keys()
            .filter(|(r, id)| !crate::compiler::registry::pinned(r).unwrap().contains(id))
            .collect();
        assert_eq!(stray.len(), 1, "{stray:?}");
        assert!(parse_table("attribute\tminecraft:luck\tharmless\t-\n").is_err());
        assert!(
            parse_table("attribute\tminecraft:luck\tnone\t-\nattribute\tminecraft:luck\tany\t-\n")
                .is_err()
        );
        assert!(parse_table("item\tminecraft:stick\tnone\t-\n").is_err());
        assert!(parse_table("attribute\tminecraft:luck\tnone\n").is_err());
    }

    /// Deleting any one row admits nothing the whole table refuses: the entry
    /// it classed goes to `any` (a flat table has no shorter row).
    #[test]
    fn deleting_a_row_admits_nothing() {
        let text = include_str!("../../../data/enchantment-effects-1.21.11.tsv");
        let rows: Vec<&str> = text
            .lines()
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .collect();
        let mut to_any = 0;
        for gone in &rows {
            let rest: String = text
                .lines()
                .filter(|l| l != gone)
                .map(|l| format!("{l}\n"))
                .collect();
            let t = parse_table(&rest).unwrap();
            let cols: Vec<&str> = gone.split('\t').collect();
            assert!(!t.contains_key(&(cols[0].to_string(), cols[1].to_string())));
            to_any += 1;
        }
        println!(
            "enchantment-effect table: {} deletion(s), {to_any} to `any`, 0 to a shorter row",
            rows.len()
        );
        assert_eq!(to_any, rows.len());
    }
}
