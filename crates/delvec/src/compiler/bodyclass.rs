//! **What a body of each entity type does** (spec-0148 §8.1): the reader of
//! `crates/delvec/data/body-classes-1.21.11.tsv`, written by
//! `tools/maintenance/dump-body-classes.py` from the pinned jar (provenance in
//! `crates/delvec/data/PROVENANCE.md`). One row per entity type of the pinned
//! registry; sizes stay in `entity-bodies-1.21.11.json`.
//!
//! Each column is answered by a mechanical measure or by a declared reading
//! the dumper holds with its read site. A column no reading classes stands at
//! its most adverse value and the row names it unread ([`BodyClass::unread`]);
//! an id the table does not hold answers the most adverse value of every
//! column ([`body_class`]).

use std::collections::BTreeMap;
use std::sync::OnceLock;

const BODY_CLASSES_TSV: &str = include_str!("../../data/body-classes-1.21.11.tsv");

/// How a body moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Moves {
    /// It stays where it is put.
    Still,
    /// Gravity and pushes move it, nothing else.
    Falls,
    /// It moves by itself: a mob, a projectile, a vehicle its passenger steers.
    Itself,
}

/// What a body can do to another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Harms {
    /// Nothing.
    No,
    /// A mob that attacks.
    Fights,
    /// It hurts what it meets or where it lands.
    Strikes,
}

/// The box a body can change blocks in, around where it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeBox {
    /// The column beneath where it is made.
    Column,
    /// Its frame grown by this many cells.
    Frame(u32),
}

/// Whether a body changes blocks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangesBlocks {
    /// It changes none.
    No,
    /// Only under a world rule the engine holds off (`mob_griefing`): read as
    /// [`ChangesBlocks::No`] in a delve.
    Ruled,
    /// It changes blocks. `blocks` names what it can write — a block id, a
    /// class (`doors_by_hand`, `beds`) or `carried` (the block it carries) —
    /// and `within` the box; both `None` when the row cannot state them, which
    /// bounds nothing.
    Yes {
        /// What it can write.
        blocks: Option<Vec<&'static str>>,
        /// Where.
        within: Option<ChangeBox>,
    },
}

/// **The row of one entity type** (spec-0148 §8.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BodyClass {
    /// Another body cannot pass through it and can stand on it.
    pub solid: bool,
    /// How it moves.
    pub moves: Moves,
    /// What it can do to another body.
    pub harms: Harms,
    /// Whether it changes blocks.
    pub changes_blocks: ChangesBlocks,
    /// It runs commands or makes bodies (a command block or spawner minecart).
    pub runs_commands: bool,
    /// The columns no reading classes, each at its most adverse value.
    pub unread: Vec<&'static str>,
}

impl BodyClass {
    /// The most adverse row: what an id the table does not hold answers.
    #[must_use]
    pub fn most_adverse() -> BodyClass {
        BodyClass {
            solid: true,
            moves: Moves::Itself,
            harms: Harms::Strikes,
            changes_blocks: ChangesBlocks::Yes {
                blocks: None,
                within: None,
            },
            runs_commands: true,
            unread: COLUMNS.to_vec(),
        }
    }

    /// Whether every column is answered by a measure or a reading.
    #[must_use]
    pub fn is_read(&self) -> bool {
        self.unread.is_empty()
    }
}

/// The five columns, in the table's order.
pub const COLUMNS: [&str; 5] = ["solid", "moves", "harms", "changes_blocks", "runs_commands"];

fn parse_changes(cell: &'static str, line: &str) -> ChangesBlocks {
    match cell {
        "no" => ChangesBlocks::No,
        "ruled" => ChangesBlocks::Ruled,
        "yes" => ChangesBlocks::Yes {
            blocks: None,
            within: None,
        },
        c => {
            let mut parts = c.splitn(3, ':');
            let (Some("yes"), Some(blocks), Some(within)) =
                (parts.next(), parts.next(), parts.next())
            else {
                panic!("body `changes_blocks` {c:?}: {line:?}");
            };
            let within = if within == "column" {
                ChangeBox::Column
            } else {
                ChangeBox::Frame(
                    within
                        .strip_prefix("frame+")
                        .and_then(|n| n.parse().ok())
                        .unwrap_or_else(|| panic!("body change box {within:?}: {line:?}")),
                )
            };
            ChangesBlocks::Yes {
                blocks: Some(blocks.split('|').collect()),
                within: Some(within),
            }
        }
    }
}

fn rows() -> &'static BTreeMap<&'static str, BodyClass> {
    static ROWS: OnceLock<BTreeMap<&'static str, BodyClass>> = OnceLock::new();
    ROWS.get_or_init(|| {
        BODY_CLASSES_TSV
            .lines()
            .filter(|l| !l.starts_with('#'))
            .map(|line| {
                let cols: Vec<&'static str> = line.split('\t').collect();
                let [id, solid, moves, harms, changes, runs, unread] = cols[..] else {
                    panic!("body class row is not seven columns: {line:?}");
                };
                let row = BodyClass {
                    solid: match solid {
                        "yes" => true,
                        "no" => false,
                        _ => panic!("body `solid` {solid:?}: {line:?}"),
                    },
                    moves: match moves {
                        "still" => Moves::Still,
                        "falls" => Moves::Falls,
                        "self" => Moves::Itself,
                        _ => panic!("body `moves` {moves:?}: {line:?}"),
                    },
                    harms: match harms {
                        "no" => Harms::No,
                        "fights" => Harms::Fights,
                        "strikes" => Harms::Strikes,
                        _ => panic!("body `harms` {harms:?}: {line:?}"),
                    },
                    changes_blocks: parse_changes(changes, line),
                    runs_commands: match runs {
                        "yes" => true,
                        "no" => false,
                        _ => panic!("body `runs_commands` {runs:?}: {line:?}"),
                    },
                    unread: if unread == "-" {
                        Vec::new()
                    } else {
                        unread
                            .split(',')
                            .inspect(|c| {
                                assert!(COLUMNS.contains(c), "body unread column {c:?}: {line:?}");
                            })
                            .collect()
                    },
                };
                (id, row)
            })
            .collect()
    })
}

/// **What does a body of this type do?** — the row of the pinned table, by a
/// bare or namespaced id; [`BodyClass::most_adverse`] for an id it does not
/// hold.
pub fn body_class(entity: &str) -> BodyClass {
    let id = delvewright_dsl::registry::namespaced_entity(entity);
    rows()
        .get(id.as_str())
        .cloned()
        .unwrap_or_else(BodyClass::most_adverse)
}

/// The number of rows the table holds — one per pinned entity type.
pub fn body_class_row_count() -> usize {
    rows().len()
}

/// Every type the table holds, in id order.
pub fn body_class_ids() -> impl Iterator<Item = &'static str> {
    rows().keys().copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn registry() -> Vec<String> {
        serde_json::from_str(include_str!("../../data/entities-1.21.11.json"))
            .expect("the vendored entity registry parses")
    }

    /// **The body table is complete** (spec-0148 §8.1): one row per entity type
    /// of the pinned registry, every row parsed; the counts per column printed
    /// with their denominator.
    #[test]
    fn the_body_table_holds_every_pinned_entity_type() {
        let reg = registry();
        let mut per: BTreeMap<String, usize> = BTreeMap::new();
        let mut unread_rows = 0;
        for id in &reg {
            let row = body_class(id);
            assert!(rows().contains_key(id.as_str()), "{id} has a body row");
            for c in &row.unread {
                *per.entry(format!("unread {c}")).or_default() += 1;
            }
            unread_rows += usize::from(!row.is_read());
            *per.entry(format!("solid {}", row.solid)).or_default() += 1;
            *per.entry(format!("moves {:?}", row.moves)).or_default() += 1;
            *per.entry(format!("harms {:?}", row.harms)).or_default() += 1;
            let ch = match row.changes_blocks {
                ChangesBlocks::No => "no",
                ChangesBlocks::Ruled => "ruled",
                ChangesBlocks::Yes { within: None, .. } => "yes, no box",
                ChangesBlocks::Yes { .. } => "yes, a box",
            };
            *per.entry(format!("changes_blocks {ch}")).or_default() += 1;
            *per.entry(format!("runs_commands {}", row.runs_commands))
                .or_default() += 1;
        }
        eprintln!(
            "body table: {} row(s) against {} pinned entity type(s); {unread_rows} with an unread column; {per:?}",
            body_class_row_count(),
            reg.len()
        );
        assert_eq!(body_class_row_count(), reg.len(), "one row per pinned type");
        assert!(reg.len() > 100);
    }

    /// **An id the table does not hold is the most adverse body** (spec-0148
    /// acceptance criterion 12).
    #[test]
    fn an_unknown_type_is_the_most_adverse_body() {
        for id in ["minecraft:not_a_body", "other:zombie", "not_a_body"] {
            let row = body_class(id);
            assert!(row.solid, "{id}: solid");
            assert_eq!(row.moves, Moves::Itself, "{id}");
            assert_eq!(row.harms, Harms::Strikes, "{id}");
            assert_eq!(
                row.changes_blocks,
                ChangesBlocks::Yes {
                    blocks: None,
                    within: None
                },
                "{id}"
            );
            assert!(row.runs_commands, "{id}");
            assert!(!row.is_read(), "{id}");
        }
        // Read by a bare id as by a namespaced one.
        assert_eq!(body_class("zombie"), body_class("minecraft:zombie"));
    }

    /// **`harms` agrees with the game's own hostile lists** (spec-0148 §8.1), two
    /// records made by other methods: every type `peaceful-despawn-1.21.11.json`
    /// lists fights or strikes; every type `entity-engagement-1.21.11.json`
    /// gives the category `monster` fights or strikes, or is a type the game
    /// keeps on peaceful whose `harms` a reading answers `no` — a mount the
    /// category spawns at night under a rider that fights (`zombie_horse`:
    /// `ZombieHorse.addBehaviourGoals` adds `FloatGoal` and `TemptGoal` alone).
    #[test]
    fn harms_agrees_with_the_games_hostile_lists() {
        let peaceful = delvewright_dsl::registry::peaceful_despawn();
        let engagement: BTreeMap<String, serde_json::Value> =
            serde_json::from_str(include_str!("../../data/entity-engagement-1.21.11.json"))
                .expect("the engagement table parses");
        let monsters: Vec<&String> = engagement
            .iter()
            .filter(|(_, v)| v["category"] == "monster")
            .map(|(k, _)| k)
            .collect();
        let mut mounts = Vec::new();
        for id in peaceful {
            let h = body_class(id).harms;
            assert!(matches!(h, Harms::Fights | Harms::Strikes), "{id}: {h:?}");
        }
        for id in &monsters {
            let row = body_class(id);
            if matches!(row.harms, Harms::Fights | Harms::Strikes) {
                continue;
            }
            assert!(
                !peaceful.contains(*id) && !row.unread.contains(&"harms"),
                "{id}: a monster that harms nothing must be one the game keeps on peaceful, read so"
            );
            mounts.push(id.as_str());
        }
        eprintln!(
            "harms compared: {} peaceful-despawn type(s), {} monster-category type(s); \
             read as harming nothing: {mounts:?}",
            peaceful.len(),
            monsters.len()
        );
        assert!(!peaceful.is_empty() && !monsters.is_empty());
    }

    /// **The command-running bodies are refused material** (spec-0148 §8.1):
    /// exactly the command block and spawner minecarts run commands.
    #[test]
    fn exactly_the_two_minecarts_run_commands() {
        let runs: Vec<&str> = body_class_ids()
            .filter(|id| body_class(id).runs_commands)
            .collect();
        eprintln!("bodies that run commands: {runs:?}");
        assert_eq!(
            runs,
            [
                "minecraft:command_block_minecart",
                "minecraft:spawner_minecart"
            ]
        );
    }
}
