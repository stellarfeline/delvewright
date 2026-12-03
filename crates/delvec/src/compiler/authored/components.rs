//! **A stack carries components** (spec-0144 §7): `Stack::components`, a map
//! from a component of the pinned `data_component_type` registry to its value
//! in the game's own JSON form, judged by its key and nothing else.
//!
//! - The key is a component of the registry, `minecraft:` taken when no
//!   namespace is written; `!<id>` removes a component the item has by default
//!   and is judged as a write of that component ([`key`]). Anything else is
//!   `DW1148`.
//! - A component whose fact a typed field of the stack owns is `DW1152`,
//!   naming the field ([`OWNED`]).
//! - Every other component takes its class from
//!   `data/item-components-1.21.11.tsv`; a component no row reaches is `any`.
//!   Only `none` is admitted; any other class is `DW1149`, naming the row.
//! - A top-level key of `custom_data` under the engine's prefix
//!   ([`crate::compiler::reserved::CUSTOM_DATA_PREFIX`]) is `DW1150`, at the
//!   key's pointer: the engine's mark and the author's data are one compound.
//!
//! Whether the game accepts a value is judged by the pinned server: the
//! generated class-apply PackTest asserts each authored component of a kit
//! stack on the player who was handed it.

use std::collections::{BTreeMap, BTreeSet};

use delvewright_dsl::stack::{StackSiteKind, for_each_stack};
use delvewright_dsl::{Campaign, Diagnostic, DwCode, ExitTier, codes};
use serde_json::Value;

use super::{DW_AUTHORED_ID_UNKNOWN, DW_AUTHORED_WRITE_REACHES_PROOFS, WriteClass};

delvewright_dsl::dw_code! {
    /// `DW1152` (spec-0144 §10): a `components` key whose fact a typed field
    /// of the stack owns — `custom_name` (`name`), `enchantments` and
    /// `stored_enchantments` (`enchantments`), `potion_contents` (`contents`),
    /// `fireworks` (`fireworks`). One fact has one home.
    pub const DW_COMPONENT_OWNED_BY_FIELD: DwCode = DwCode::new("DW1152", ExitTier::Build, Kind::Validity);
}

/// The registry a key is held to.
pub const REGISTRY: &str = "data_component_type";

/// The table's path, as a diagnostic names it.
pub const TABLE: &str = "crates/delvec/data/item-components-1.21.11.tsv";

/// The component the engine's mark and the author's own data share.
pub const CUSTOM_DATA: &str = "minecraft:custom_data";

/// The components whose fact a typed field of `Stack` owns, with that field.
pub const OWNED: &[(&str, &str)] = &[
    ("minecraft:custom_name", "name"),
    ("minecraft:enchantments", "enchantments"),
    ("minecraft:fireworks", "fireworks"),
    ("minecraft:potion_contents", "contents"),
    ("minecraft:stored_enchantments", "enchantments"),
];

/// A `components` key, read: the component it names and whether it removes
/// it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub struct Key {
    /// The component id, namespaced.
    pub id: String,
    /// `!<id>`: the component is removed from the item's defaults.
    pub removed: bool,
}

/// **The one reading of a `components` key**, which the check and every
/// writer of a stack share: `!` marks a removal, and a key with no namespace
/// is in `minecraft:`.
pub fn key(raw: &str) -> Key {
    let (removed, rest) = match raw.strip_prefix('!') {
        Some(r) => (true, r),
        None => (false, raw),
    };
    let id = if rest.contains(':') {
        rest.to_string()
    } else {
        format!("minecraft:{rest}")
    };
    Key { id, removed }
}

/// The component table: each classed component and its class.
pub fn table() -> &'static BTreeMap<String, WriteClass> {
    static TABLE_ROWS: std::sync::LazyLock<BTreeMap<String, WriteClass>> =
        std::sync::LazyLock::new(|| {
            parse_table(include_str!("../../../data/item-components-1.21.11.tsv"))
                .expect("the vendored component table parses")
        });
    &TABLE_ROWS
}

/// Parse a component table: `#` lines are comments, every other line is
/// `<component>\t<class>`. `Err` names the first line that is neither, and a
/// component given two rows.
pub fn parse_table(text: &str) -> Result<BTreeMap<String, WriteClass>, String> {
    let mut out = BTreeMap::new();
    for (n, line) in text.lines().enumerate() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut cols = line.split('\t');
        let (Some(id), Some(class), None) = (cols.next(), cols.next(), cols.next()) else {
            return Err(format!("line {}: not two columns", n + 1));
        };
        let class = WriteClass::parse(class)
            .ok_or_else(|| format!("line {}: `{class}` is no class", n + 1))?;
        if out.insert(id.to_string(), class).is_some() {
            return Err(format!("line {}: `{id}` has a second row", n + 1));
        }
    }
    Ok(out)
}

/// The class of a component: its row's, or `any` when no row reaches it.
pub fn class_of(id: &str) -> WriteClass {
    table().get(id).copied().unwrap_or(WriteClass::Any)
}

/// **What a stack's component key is, to the rules of a stack's components**
/// (spec-0144 §7): the one judgement of a key that a document's stack
/// ([`check`]) and a command's stack (an authored `give`, spec-0148 §9) both
/// take, so one key keeps one answer whichever door wrote it.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Verdict {
    /// Not a component of the pinned registry (`DW1148`).
    Unknown,
    /// A fact a typed field of the stack owns, with that field.
    Owned(&'static str),
    /// Of a class other than `none` (`DW1149`).
    Class(WriteClass),
    /// `custom_data` holding keys under the engine's prefix (`DW1150`).
    EngineKeys(Vec<String>),
    /// Admitted.
    Admitted,
}

/// **Judge one component key** read by [`key`], with the top-level keys of
/// its value where it is `custom_data`.
pub fn verdict(k: &Key, custom_data_keys: &[String]) -> Verdict {
    if !registry().contains(&k.id) {
        return Verdict::Unknown;
    }
    if let Some((_, field)) = OWNED.iter().find(|(id, _)| *id == k.id) {
        return Verdict::Owned(field);
    }
    let class = class_of(&k.id);
    if class != WriteClass::None {
        return Verdict::Class(class);
    }
    if k.id == CUSTOM_DATA && !k.removed {
        let engines: Vec<String> = custom_data_keys
            .iter()
            .filter(|key| crate::compiler::reserved::custom_data_key_is_engines(key))
            .cloned()
            .collect();
        if !engines.is_empty() {
            return Verdict::EngineKeys(engines);
        }
    }
    Verdict::Admitted
}

/// The pinned component registry.
fn registry() -> &'static BTreeSet<String> {
    crate::compiler::registry::pinned(REGISTRY).expect("the component registry is vendored")
}

/// What the component check examined, zeroes included.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Binding {
    /// Stacks examined, at every site.
    pub stacks: usize,
    /// Stacks carrying at least one authored component.
    pub carrying: usize,
    /// Authored components examined.
    pub components: usize,
    /// The site kinds a carrying stack stands at.
    pub sites: BTreeSet<StackSiteKind>,
}

impl Binding {
    /// The examined line `delvec validate` prints.
    pub fn line(&self) -> String {
        let classed = registry()
            .iter()
            .filter(|id| table().contains_key(*id))
            .count();
        format!(
            "components: {} of {} stack(s) carry {} authored component(s), at {} site kind(s); \
             table: {classed}/{} components classed by a row, the rest `any`",
            self.carrying,
            self.stacks,
            self.components,
            self.sites.len(),
            registry().len(),
        )
    }
}

/// A JSON pointer segment for a key (RFC 6901: `~` and `/` escaped).
fn segment(k: &str) -> String {
    k.replace('~', "~0").replace('/', "~1")
}

/// Whether a value holds a JSON `null` anywhere — a value no NBT form has.
fn holds_null(v: &Value) -> bool {
    match v {
        Value::Null => true,
        Value::Array(a) => a.iter().any(holds_null),
        Value::Object(o) => o.values().any(holds_null),
        _ => false,
    }
}

/// **Every authored component, asked the same questions** (spec-0144 §7): at
/// every site a stack is written, each key is a component of the pinned
/// registry (`DW1148`), is not a fact a typed field owns (`DW1152`), and is of
/// class `none` (`DW1149`); a removal's value is `{}`, no value holds `null`,
/// and no component is named twice (`DW0100`).
pub fn check(c: &Campaign) -> (Vec<Diagnostic>, Binding) {
    let mut d = Vec::new();
    let mut b = Binding::default();
    for_each_stack(c, &mut |at| {
        b.stacks += 1;
        let s = &*at.stack;
        if s.components.is_empty() {
            return;
        }
        b.carrying += 1;
        b.sites.insert(at.kind);
        let mut seen: BTreeMap<String, &str> = BTreeMap::new();
        for (raw, value) in &s.components {
            b.components += 1;
            let path = format!("{}/components/{}", at.path, segment(raw));
            let k = key(raw);
            let what = format!("{} `{}`", at.kind.word(), s.item);
            if let Some(first) = seen.insert(k.id.clone(), raw) {
                d.push(Diagnostic::error(
                    codes::SCHEMA,
                    at.stage,
                    &path,
                    format!(
                        "{what} names the component `{}` twice, as `{first}` and as `{raw}`, and \
                         a stack carries a component once. Keep one of the two keys.",
                        k.id
                    ),
                ));
                continue;
            }
            let cd_keys: Vec<String> = value
                .as_object()
                .into_iter()
                .flat_map(|o| o.keys().cloned())
                .collect();
            let v = verdict(&k, &cd_keys);
            if v == Verdict::Unknown {
                let near = nearest(&k.id);
                d.push(Diagnostic::error(
                    DW_AUTHORED_ID_UNKNOWN,
                    at.stage,
                    &path,
                    format!(
                        "{what} carries the component `{raw}`, and the pinned 1.21.11 \
                         `{REGISTRY}` registry holds no `{}`. Write a component the game \
                         registers{near}.",
                        k.id
                    ),
                ));
                continue;
            }
            if let Verdict::Owned(field) = v {
                d.push(Diagnostic::error(
                    DW_COMPONENT_OWNED_BY_FIELD,
                    at.stage,
                    &path,
                    format!(
                        "{what} writes `{}` in `components`, and the stack's own `{field}` \
                         field holds that fact. Write it as `{field}` and remove the key from \
                         `components`.",
                        k.id
                    ),
                ));
                continue;
            }
            if let Verdict::Class(class) = v {
                let row = if table().contains_key(&k.id) {
                    format!("its row in `{TABLE}` classes it `{}`", class.word())
                } else {
                    format!("no row of `{TABLE}` classes it, so it is `any`")
                };
                d.push(Diagnostic::error(
                    DW_AUTHORED_WRITE_REACHES_PROOFS,
                    at.stage,
                    &path,
                    format!(
                        "{what} carries the component `{}`: {row}, and a component of that \
                         class can change what the proofs know a player holds, survives or \
                         reaches, which no step of the engine reads or bounds yet. Remove the \
                         key; a component that changes only how a stack looks, sounds, reads \
                         or strikes is admitted.",
                        k.id
                    ),
                ));
                continue;
            }
            // spec-0144 §5.3: the engine's mark and the author's `custom_data`
            // are one compound, so a key under the engine's prefix writes the
            // engine's own state.
            if let Verdict::EngineKeys(engines) = &v {
                for key in engines {
                    d.push(Diagnostic::error(
                        super::DW_AUTHORED_ENGINE_STATE,
                        at.stage,
                        format!("{path}/{}", segment(key)),
                        format!(
                            "{what} carries the `custom_data` key `{key}`, under the prefix \
                             `{}` the engine writes its own mark with: the two are one \
                             compound on the stack, so the key writes the engine's state. Name \
                             the key outside the prefix",
                            crate::compiler::reserved::CUSTOM_DATA_PREFIX
                        ),
                    ));
                }
                if !engines.is_empty() {
                    continue;
                }
            }
            if k.removed && value != &Value::Object(serde_json::Map::new()) {
                d.push(Diagnostic::error(
                    codes::SCHEMA,
                    at.stage,
                    &path,
                    format!(
                        "{what} removes `{}` with the value {value}, and a removal carries no \
                         value. Write `{{}}` as its value.",
                        k.id
                    ),
                ));
                continue;
            }
            if holds_null(value) {
                d.push(Diagnostic::error(
                    codes::SCHEMA,
                    at.stage,
                    &path,
                    format!(
                        "{what} gives `{}` a value holding `null`, which the game's item data \
                         has no form for. Remove the `null`, or the field that holds it.",
                        k.id
                    ),
                ));
            }
        }
    });
    (d, b)
}

/// ", e.g. `minecraft:<nearest>`" for the registry entries closest to `id`,
/// or nothing when none is near.
fn nearest(id: &str) -> String {
    let bare = id.rsplit(':').next().unwrap_or(id);
    let near: Vec<&String> = registry()
        .iter()
        .filter(|r| {
            let rb = r.rsplit(':').next().unwrap_or(r);
            rb.contains(bare) || bare.contains(rb)
        })
        .take(3)
        .collect();
    if near.is_empty() {
        String::new()
    } else {
        format!(
            ", such as {}",
            near.iter()
                .map(|n| format!("`{n}`"))
                .collect::<Vec<_>>()
                .join(", ")
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The table is held to the registry** (spec-0144 §7, acceptance 5):
    /// every row names a component of the pinned registry, every registry
    /// entry resolves to a row or to `any`, and the counts are printed with
    /// their denominator.
    #[test]
    fn the_table_is_held_to_the_registry() {
        let reg = registry();
        assert_eq!(reg.len(), 104, "the pinned data_component_type registry");
        let stray: Vec<&String> = table().keys().filter(|k| !reg.contains(*k)).collect();
        assert!(stray.is_empty(), "rows naming no component: {stray:?}");
        let classed = reg.iter().filter(|id| table().contains_key(*id)).count();
        let any = reg.len() - classed;
        println!(
            "component table: {} entries enumerated from `{REGISTRY}`; {classed} classed by a \
             row, {any} left to `any`",
            reg.len()
        );
        assert_eq!(classed + any, reg.len());
        assert_eq!(classed, 23, "the rows spec-0144 §7 enters as `none`");
        for (id, _) in OWNED {
            assert!(reg.contains(*id), "{id}");
            assert!(!table().contains_key(*id), "{id} is owned, never classed");
        }
    }

    /// A row naming no component of the registry is red; a word that is no
    /// class, and a component given two rows, do not parse.
    #[test]
    fn a_row_naming_nothing_is_red() {
        let planted = format!(
            "{}minecraft:not_a_component\tnone\n",
            include_str!("../../../data/item-components-1.21.11.tsv")
        );
        let t = parse_table(&planted).unwrap();
        let stray: Vec<&String> = t.keys().filter(|k| !registry().contains(*k)).collect();
        assert_eq!(stray, vec!["minecraft:not_a_component"]);
        assert!(parse_table("minecraft:rarity\tharmless\n").is_err());
        assert!(parse_table("minecraft:rarity\tnone\nminecraft:rarity\tany\n").is_err());
    }

    #[test]
    fn a_key_is_read_once() {
        assert_eq!(
            key("rarity"),
            Key {
                id: "minecraft:rarity".into(),
                removed: false
            }
        );
        assert_eq!(
            key("!minecraft:tooltip_display"),
            Key {
                id: "minecraft:tooltip_display".into(),
                removed: true
            }
        );
        assert_eq!(class_of("minecraft:glider"), WriteClass::Any);
        assert_eq!(class_of("minecraft:rarity"), WriteClass::None);
    }
}
