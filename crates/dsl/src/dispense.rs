//! **What the game's dispenser does with an item, and the shot it fires**
//! (spec-0146 §7), read from `crates/dsl/data/dispenser-acts-1.21.11.tsv`.
//!
//! The table is written by `tools/maintenance/dump-dispenser-acts.py` from the
//! pinned server and client jars (provenance in `crates/delvec/data/PROVENANCE.md`):
//! one row per item of the pinned item registry, naming the behaviour class
//! the dispenser acts with and, where one is read, the entity a `summon` lays
//! for that act. The `#@` header lines are the shot's numbers — the dispense
//! position, the power, and the sound of a launch and of an empty fire — each
//! read from the jar by the dumper, never typed here.
//!
//! A trap fires its dispenser by command (`compiler::dispense` resolves the
//! cell and its facing; `emit::trap` writes the act). An item with no command
//! form is refused where the trap declares it (`DW1165`, [`crate::trap`]).

use std::collections::BTreeMap;
use std::sync::OnceLock;

/// The pinned jars' dispenser table.
const ACTS_TSV: &str = include_str!("../data/dispenser-acts-1.21.11.tsv");

/// The class the game's dispenser acts with when it fires a projectile item.
pub const PROJECTILE_BEHAVIOUR: &str = "net.minecraft.core.dispenser.ProjectileDispenseBehavior";

/// One item's row: what the dispenser does with it, and its command form.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct DispenserAct {
    /// The item id (`minecraft:arrow`).
    pub item: String,
    /// The mapped class of the behaviour the dispenser acts with.
    pub behaviour: String,
    /// The entity id a `summon` lays for the act, where one is read.
    pub form: Option<String>,
    /// The read site of the form.
    pub read: Option<String>,
}

impl DispenserAct {
    /// The behaviour's simple class name (`ProjectileDispenseBehavior`), as a
    /// refusal names it.
    pub fn behaviour_name(&self) -> &str {
        self.behaviour.rsplit('.').next().unwrap_or(&self.behaviour)
    }
}

/// A sound the dispenser makes, as the pinned client plays the level event
/// the server posts.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct DispenserSound {
    /// The level event the server posts (`1002`, `1001`).
    pub event: u32,
    /// The sound id (`minecraft:block.dispenser.launch`).
    pub id: String,
    /// The `playsound` source the client plays it on (`block`).
    pub source: String,
    /// The volume, as the client's call writes it.
    pub volume: String,
    /// The pitch, as the client's call writes it.
    pub pitch: String,
}

/// The shot a dispenser fires a projectile with, read from the pinned jar.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DispenserShot {
    /// How far along the facing from the dispenser's centre the projectile is
    /// placed.
    pub offset: f64,
    /// How far above that point it is placed.
    pub lift: f64,
    /// The speed along the facing.
    pub power: f64,
    /// The scatter the game adds, which a command does not (ADR-0006).
    pub uncertainty: f64,
    /// What a launch sounds like.
    pub launch: DispenserSound,
    /// What a fire from an empty dispenser sounds like.
    pub fail: DispenserSound,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Table {
    rows: BTreeMap<String, DispenserAct>,
    shot: DispenserShot,
}

fn table() -> &'static Table {
    static T: OnceLock<Table> = OnceLock::new();
    T.get_or_init(|| {
        let mut rows = BTreeMap::new();
        let mut nums: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for line in ACTS_TSV.lines() {
            if let Some(rest) = line.strip_prefix("#@ ") {
                let mut w = rest.split(' ');
                let key = w.next().expect("a `#@` line names its number");
                nums.insert(key, w.collect());
                continue;
            }
            if line.starts_with('#') || line.is_empty() {
                continue;
            }
            let f: Vec<&str> = line.split('\t').collect();
            assert_eq!(f.len(), 4, "dispenser-acts row: {line}");
            let opt = |s: &str| (s != "-").then(|| s.to_string());
            rows.insert(
                f[0].to_string(),
                DispenserAct {
                    item: f[0].to_string(),
                    behaviour: f[1].to_string(),
                    form: opt(f[2]),
                    read: opt(f[3]),
                },
            );
        }
        let num = |k: &str| -> f64 {
            nums.get(k)
                .and_then(|v| v.first())
                .and_then(|s| s.parse().ok())
                .unwrap_or_else(|| panic!("dispenser-acts table: no `#@ {k}` number"))
        };
        let sound = |k: &str| -> DispenserSound {
            let v = nums
                .get(k)
                .unwrap_or_else(|| panic!("dispenser-acts table: no `#@ {k}` sound"));
            assert_eq!(v.len(), 5, "dispenser-acts `#@ {k}`: {v:?}");
            DispenserSound {
                event: v[0].parse().expect("a level event number"),
                id: v[1].to_string(),
                source: v[2].to_string(),
                volume: v[3].to_string(),
                pitch: v[4].to_string(),
            }
        };
        let shot = DispenserShot {
            offset: num("offset"),
            lift: num("lift"),
            power: num("power"),
            uncertainty: num("uncertainty"),
            launch: sound("launch"),
            fail: sound("fail"),
        };
        Table { rows, shot }
    })
}

/// The row of `item` (a namespaced id), or `None` for an id the pinned item
/// registry does not hold.
pub fn act(item: &str) -> Option<&'static DispenserAct> {
    table().rows.get(item)
}

/// Every row, sorted by item id.
pub fn acts() -> impl Iterator<Item = &'static DispenserAct> {
    table().rows.values()
}

/// The shot every projectile form is fired with.
pub fn shot() -> &'static DispenserShot {
    &table().shot
}

/// The payload verbs that do what a dispenser acting with `act`'s behaviour
/// would, as a refusal of an item with no command form names them.
pub fn remedy_verbs(act: &DispenserAct) -> &'static str {
    match act.behaviour_name() {
        "ProjectileDispenseBehavior" => {
            "`volley` (a projectile fired along a lane at a zone) or `damage` (harm to a volume)"
        }
        "DefaultDispenseItemBehavior" | "EquipmentDispenseItemBehavior" => {
            "`give-item` (the item into the party's hands) or `damage` (harm to a volume)"
        }
        _ => {
            "`set-block` or `fill-region` (a block or fluid laid), `spawn-wave` (a body placed) or \
             `damage` (harm to a volume)"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The three items the table reads a form for, and no other: each a
    /// projectile behaviour, each an arrow.
    #[test]
    fn exactly_the_arrows_carry_a_form() {
        let with: Vec<(&str, &str)> = acts()
            .filter_map(|a| a.form.as_deref().map(|f| (a.item.as_str(), f)))
            .collect();
        assert_eq!(
            with,
            vec![
                ("minecraft:arrow", "minecraft:arrow"),
                ("minecraft:spectral_arrow", "minecraft:spectral_arrow"),
                ("minecraft:tipped_arrow", "minecraft:arrow"),
            ]
        );
        for (item, _) in &with {
            assert_eq!(act(item).unwrap().behaviour, PROJECTILE_BEHAVIOUR);
            assert!(act(item).unwrap().read.is_some());
        }
        let projectiles = acts()
            .filter(|a| a.behaviour == PROJECTILE_BEHAVIOUR)
            .count();
        println!(
            "dispenser acts: {} rows, {projectiles} projectile behaviours, {} forms",
            acts().count(),
            with.len()
        );
        assert_eq!(projectiles, 13, "spec-0146 R6: thirteen projectile items");
    }

    /// The shot's numbers are the table's `#@` lines, parsed.
    #[test]
    fn the_shot_is_the_tables() {
        let s = shot();
        assert_eq!(
            (s.offset, s.lift, s.power, s.uncertainty),
            (0.7, 0.1, 1.1, 6.0)
        );
        assert_eq!(s.launch.event, 1002);
        assert_eq!(s.launch.id, "minecraft:block.dispenser.launch");
        assert_eq!(s.fail.event, 1001);
        assert_eq!(s.fail.id, "minecraft:block.dispenser.fail");
        for snd in [&s.launch, &s.fail] {
            assert_eq!(
                (snd.source.as_str(), snd.volume.as_str(), snd.pitch.as_str()),
                ("block", "1.0", "1.2")
            );
        }
    }

    #[test]
    fn a_bucket_is_no_projectile() {
        let lava = act("minecraft:lava_bucket").unwrap();
        assert!(lava.form.is_none());
        assert_ne!(lava.behaviour, PROJECTILE_BEHAVIOUR);
        let snow = act("minecraft:snowball").unwrap();
        assert!(snow.form.is_none());
        assert_eq!(snow.behaviour_name(), "ProjectileDispenseBehavior");
        assert!(act("minecraft:no_such_item").is_none());
    }
}
