//! **What a picture is staged with** (spec-0155): the bodies placed for one
//! showcase picture alone, the world's bodies left out of it, and the air it is
//! taken in.
//!
//! A stage belongs to a camera of `design/cameras.json` ([`super::camera::Camera::stage`])
//! and to nothing else. It emits nothing: no function, no world, no proof reads
//! it, and the picture's manifest writes it out, so a staged picture says that it
//! is one. A body stands in the renderer's own words — the kind and the compound
//! as the game writes them (`nbt`), and the moment it is caught in, which a save
//! does not hold: a stride, a swing, an item in use, a joint turned by hand.
//!
//! What can be wrong with a stage is refused where it is entered, under one
//! code ([`DW_STAGE`]) with the reason in its words: a number out of its range
//! as the record is read ([`PictureStage::check`]), and what only the campaign and the
//! camera's world can answer — a rig, a clip, a skin, a kind, a joint, a body in
//! a wall or over air — before a frame is drawn ([`PictureStage::set`]).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use delvewright_dsl::rig::{Clip, Rig, Transform};
use delvewright_dsl::{DwCode, ExitTier, Facing, ItemRegistry};
use lumenwright::world::{Entity, Joint, Using};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::compiler::blockstate::BlockMap;
use crate::compiler::view::world::Nbt;

delvewright_dsl::dw_code! {
    /// `DW1197`: **a picture's stage cannot be set as it is written**: a body in
    /// a wall or over air, a rig, clip, tick, joint, kind, item, skin or
    /// atmosphere that is not there, or a number out of its range. The message
    /// names the camera, the body and the reason. Build tier; `delvec cameras`
    /// exits 2 on it, as on `DW0721`.
    pub const DW_STAGE: DwCode = DwCode::new("DW1197", ExitTier::Build, Kind::Validity);
}

/// Where a campaign keeps the skins only its pictures wear: they are the
/// design's, so no build ships them.
pub const STAGE_SKINS: &str = "design/stage-skins";

/// How far under its feet a standing body finds the block it stands on: a slab's
/// or a stair's half, and no more.
const FOOTING: f64 = 0.55;

/// The kinds that are a block or an item hung in the world: they have no model
/// of their own, no joints and no feet.
const DISPLAYS: [&str; 2] = ["minecraft:block_display", "minecraft:item_display"];

/// What one picture is staged with. Every field is optional; an empty stage is
/// the world as it stands.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, default)]
pub struct PictureStage {
    /// Assemblies built of the campaign's rigs, held at one tick of a clip.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub assemblies: Vec<StagedAssembly>,
    /// The atmosphere (`atmosphere/<name>`) or biome whose sky, light and fog
    /// the picture is taken in. Absent: the one at the lens.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub atmosphere: Option<String>,
    /// The bodies placed for this picture.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub bodies: Vec<StagedBody>,
    /// Draw the flame over every lit candle, as the game does.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub candle_flames: bool,
    /// Draw the game's clouds, this many ticks into their drift.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clouds: Option<f64>,
    /// Lay the game's own fog of the picture's atmosphere over an `--hq` frame.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub fog: bool,
    /// Which of the world's bodies are left out.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub hide: Vec<Hidden>,
    /// How bright the lens sees a lamp's own face in an `--hq` frame, apart from
    /// the light it casts. Absent: as bright as the light it casts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lamp_face: Option<f32>,
}

/// One body placed for a picture.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StagedBody {
    /// It hangs in the air or flies on purpose: nothing need stand under it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub aloft: bool,
    /// A mob that has seen its target: arms up, bow drawn.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub angry: bool,
    /// Ticks since it died (`0..=20`): it lies on its side at 20.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dying: Option<f32>,
    /// Its kind: `minecraft:mannequin` for a person, any living kind, or a
    /// `block_display` or `item_display`, which hangs where it is put and is
    /// all in its `nbt`.
    pub entity: String,
    /// Where its head faces, a world yaw. Absent: where the body does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub head_yaw: Option<f32>,
    /// Parts of its model turned by hand, by name (`right_arm`): degrees about
    /// x, y and z. They win over every other pose.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub joints: BTreeMap<String, [f32; 3]>,
    /// The rest of the body as the game writes it (SNBT): `equipment`, `profile`,
    /// `VillagerData`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nbt: Option<String>,
    /// How far down it looks, degrees.
    #[serde(default)]
    pub pitch: f32,
    /// Its feet, world blocks.
    pub pos: [f64; 3],
    /// It sits.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub riding: bool,
    /// A person's skin: a file of `design/stage-skins/` or `skins/`, without
    /// `.png`. Never a real player's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skin: Option<String>,
    /// How far through the swing of its main hand it is, `0..=1`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub swing: Option<f32>,
    /// Ticks it has been using the item in its hand: a bow drawn, a mug drunk.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub using: Option<f32>,
    /// The step it is caught in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub walk: Option<Walk>,
    /// Which way it faces, Minecraft yaw.
    pub yaw: f32,
}

/// A step a body is caught in.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Walk {
    /// Where in the stride: the game's walk position, one whole stride of two
    /// steps every 9.43.
    pub at: f32,
    /// How wide it steps: 0 stands, 1 runs.
    pub width: f32,
}

/// One rig held at a tick of a clip.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StagedAssembly {
    /// The clip's name in the rig.
    pub clip: String,
    /// Which way its front faces.
    pub facing: Facing,
    /// Its mark: the rig's origin, world blocks.
    pub pos: [f64; 3],
    /// `rig/<name>`.
    pub rig: String,
    /// Ticks into the clip; between two frames it is held between them.
    pub tick: f64,
}

/// The world's bodies left out of a picture: those within `radius` blocks of
/// `pos`, of `entity` when one is named.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Hidden {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entity: Option<String>,
    pub pos: [f64; 3],
    pub radius: f64,
}

impl Hidden {
    /// Whether this row leaves out a body of `kind` standing at `at`.
    pub fn takes(&self, kind: &str, at: [f64; 3]) -> bool {
        let d2: f64 = (0..3).map(|i| (at[i] - self.pos[i]).powi(2)).sum();
        d2 <= self.radius * self.radius
            && self
                .entity
                .as_deref()
                .is_none_or(|e| namespaced(e) == namespaced(kind))
    }
}

/// What a stage's names are looked up in, for the camera it belongs to.
pub struct Wardrobe<'a> {
    pub campaign: &'a Path,
    /// The campaign's own namespace, which an `atmosphere/<name>` ships in.
    pub namespace: &'a str,
    pub atmospheres: &'a [String],
    pub rigs: &'a BTreeMap<String, Result<Rig, String>>,
    /// The world the camera stands in.
    pub blocks: &'a BlockMap,
}

/// A stage ready to be drawn.
#[derive(Default)]
pub struct Set {
    pub bodies: Vec<Entity>,
    pub hide: Vec<Hidden>,
    pub biome: Option<String>,
    /// The skins the bodies wear: texture id and the file it is.
    pub skins: BTreeMap<String, PathBuf>,
    pub candle_flames: bool,
    pub clouds: Option<f64>,
    pub fog: bool,
    pub lamp_face: Option<f32>,
}

fn namespaced(id: &str) -> String {
    if id.contains(':') {
        id.to_string()
    } else {
        format!("minecraft:{id}")
    }
}

fn models() -> &'static lumenwright::scene::entities::EntityModels {
    static M: OnceLock<lumenwright::scene::entities::EntityModels> = OnceLock::new();
    M.get_or_init(lumenwright::scene::entities::EntityModels::load_builtin)
}

fn item_registry() -> &'static crate::compiler::registry::FullItemRegistry {
    static R: OnceLock<crate::compiler::registry::FullItemRegistry> = OnceLock::new();
    R.get_or_init(crate::compiler::registry::FullItemRegistry::v1_21_11)
}

impl PictureStage {
    /// What the record alone can answer: every number finite and in its range.
    pub fn check(&self) -> Result<(), String> {
        let finite = |what: String, v: &[f64]| {
            if v.iter().all(|x| x.is_finite()) {
                Ok(())
            } else {
                Err(format!("{what} is not a finite number"))
            }
        };
        let within = |what: String, v: Option<f32>, lo: f32, hi: f32| match v {
            Some(v) if !(lo..=hi).contains(&v) => Err(format!("{what} {v} is outside {lo}..={hi}")),
            _ => Ok(()),
        };
        for (i, b) in self.bodies.iter().enumerate() {
            let who = body_name(i, b);
            finite(format!("{who}: `pos`"), &b.pos)?;
            finite(
                format!("{who}: an angle"),
                &[
                    b.yaw.into(),
                    b.pitch.into(),
                    b.head_yaw.unwrap_or(0.0).into(),
                ],
            )?;
            for (j, r) in &b.joints {
                finite(format!("{who}: joint `{j}`"), &r.map(f64::from))?;
            }
            within(format!("{who}: `swing`"), b.swing, 0.0, 1.0)?;
            within(format!("{who}: `dying`"), b.dying, 0.0, 20.0)?;
            within(format!("{who}: `using`"), b.using, 0.0, 72000.0)?;
            if let Some(w) = b.walk {
                within(format!("{who}: `walk.width`"), Some(w.width), 0.0, 1.0)?;
                finite(format!("{who}: `walk.at`"), &[w.at.into()])?;
            }
        }
        for a in &self.assemblies {
            finite(format!("`{}`: `pos`", a.rig), &a.pos)?;
            if !(a.tick.is_finite() && a.tick >= 0.0) {
                return Err(format!(
                    "`{}`: `tick` {} is no moment of a clip",
                    a.rig, a.tick
                ));
            }
        }
        for h in &self.hide {
            finite("`hide`: a number".into(), &[h.pos[0], h.pos[1], h.pos[2]])?;
            if !(h.radius.is_finite() && h.radius > 0.0) {
                return Err(format!(
                    "`hide`: a radius of {} leaves out nothing",
                    h.radius
                ));
            }
        }
        finite("`clouds`".into(), &[self.clouds.unwrap_or(0.0)])?;
        within("`lamp_face`".into(), self.lamp_face, 0.0, 100.0)
    }

    /// The stage made ready for the world it is set in, or every reason it
    /// cannot be, in the record's order.
    pub fn set(&self, w: &Wardrobe<'_>) -> Result<Set, Vec<String>> {
        let mut why = Vec::new();
        let mut out = Set {
            hide: self.hide.clone(),
            candle_flames: self.candle_flames,
            clouds: self.clouds,
            fog: self.fog,
            lamp_face: self.lamp_face,
            ..Set::default()
        };
        if let Some(a) = &self.atmosphere {
            if a.contains(':') {
                out.biome = Some(a.clone());
            } else if w.atmospheres.iter().any(|x| x == a) {
                out.biome = Some(crate::compiler::atmosphere::biome_id(w.namespace, a));
            } else {
                why.push(format!(
                    "`atmosphere` `{a}` is none of the campaign's ({}), and a biome of the game \
                     is named with its namespace",
                    list(w.atmospheres.iter().map(String::as_str))
                ));
            }
        }
        for (i, b) in self.bodies.iter().enumerate() {
            match b.entity(w, &mut out.skins) {
                Ok(e) => out.bodies.push(e),
                Err(reasons) => why.extend(
                    reasons
                        .into_iter()
                        .map(|r| format!("{}: {r}", body_name(i, b))),
                ),
            }
        }
        for a in &self.assemblies {
            match a.parts(w.rigs) {
                Ok(p) => out.bodies.extend(p),
                Err(r) => why.push(format!("`{}`: {r}", a.rig)),
            }
        }
        if why.is_empty() { Ok(out) } else { Err(why) }
    }
}

fn body_name(i: usize, b: &StagedBody) -> String {
    format!("stage body {i} (`{}`)", b.entity)
}

fn list<'a>(names: impl Iterator<Item = &'a str>) -> String {
    let v: Vec<&str> = names.collect();
    if v.is_empty() {
        "it has none".to_string()
    } else {
        v.join(", ")
    }
}

impl StagedBody {
    fn entity(
        &self,
        w: &Wardrobe<'_>,
        skins: &mut BTreeMap<String, PathBuf>,
    ) -> Result<Entity, Vec<String>> {
        let mut why = Vec::new();
        let kind = namespaced(&self.entity);
        let mut c: fastnbt_map::Compound =
            match self.nbt.as_deref().map(crate::compiler::placed::parse_snbt) {
                None => Default::default(),
                Some(Ok(n)) => match fastnbt_map::of(&n) {
                    fastnbt::Value::Compound(c) => c,
                    _ => {
                        why.push("`nbt` is not a compound".to_string());
                        Default::default()
                    }
                },
                Some(Err(e)) => {
                    why.push(format!("`nbt` does not read: {e}"));
                    Default::default()
                }
            };
        for own in ["id", "Pos", "Rotation"] {
            if c.contains_key(own) {
                why.push(format!(
                    "`nbt` states `{own}`, which `entity`, `pos` and `yaw` state"
                ));
            }
        }
        for item in items_of(&c) {
            if !item_registry().contains(&item) {
                why.push(format!("it carries `{item}`, which is no item of the game"));
            }
        }
        if let Some(skin) = &self.skin {
            if kind != "minecraft:mannequin" {
                why.push("only a `minecraft:mannequin` wears a `skin`".to_string());
            }
            let found = [STAGE_SKINS, "skins"]
                .iter()
                .map(|d| w.campaign.join(d).join(format!("{skin}.png")))
                .find(|p| p.is_file());
            match found {
                Some(p) => {
                    let id = format!("delvewright:stage/{skin}");
                    skins.insert(id.clone(), p);
                    let profile = c
                        .entry("profile".to_string())
                        .or_insert_with(|| fastnbt::Value::Compound(Default::default()));
                    if let fastnbt::Value::Compound(p) = profile {
                        p.insert("texture".to_string(), fastnbt::Value::String(id));
                    }
                }
                None => why.push(format!(
                    "its skin `{skin}` is in neither `{STAGE_SKINS}/` nor `skins/`"
                )),
            }
        }
        let display = DISPLAYS.contains(&kind.as_str());
        match models().part_names(&kind) {
            None if display => {
                for j in self.joints.keys() {
                    why.push(format!("it has no joint `{j}`: a display is one piece"));
                }
            }
            None => why.push("the renderer has no body for this kind".to_string()),
            Some(parts) => {
                for j in self.joints.keys().filter(|j| !parts.contains(&j.as_str())) {
                    why.push(format!(
                        "it has no joint `{j}`: its parts are {}",
                        list(parts.iter().copied())
                    ));
                }
            }
        }
        if !display {
            why.extend(self.footing(&kind, w.blocks));
        }
        c.insert("id".to_string(), fastnbt::Value::String(kind));
        c.insert(
            "Pos".to_string(),
            fastnbt::Value::List(self.pos.map(fastnbt::Value::Double).to_vec()),
        );
        c.insert(
            "Rotation".to_string(),
            fastnbt::Value::List([self.yaw, self.pitch].map(fastnbt::Value::Float).to_vec()),
        );
        if !why.is_empty() {
            return Err(why);
        }
        let mut e = Entity::from_nbt(&c).expect("an id and a position were written");
        let p = &mut e.posture;
        p.riding = self.riding;
        p.head_yaw = self.head_yaw;
        if let Some(s) = self.walk {
            (p.walk_position, p.walk_speed) = (s.at, s.width);
        }
        p.attack = self.swing.unwrap_or(0.0);
        p.dying = self.dying.unwrap_or(0.0);
        p.aggressive = self.angry;
        p.using = self.using.map(|ticks| Using {
            ticks,
            offhand: false,
        });
        for (name, r) in &self.joints {
            p.joints.insert(
                name.clone(),
                Joint {
                    rotation: Some(*r),
                    ..Joint::default()
                },
            );
        }
        Ok(e)
    }

    /// Why this body does not stand where it is put: a full block through its
    /// middle or its head, or nothing under its feet.
    fn footing(&self, kind: &str, blocks: &BlockMap) -> Vec<String> {
        let mut why = Vec::new();
        let cell = |dy: f64| {
            [
                self.pos[0].floor() as i32,
                (self.pos[1] + dy).floor() as i32,
                self.pos[2].floor() as i32,
            ]
        };
        let height = crate::compiler::framing::shot::entity_body(kind).map_or(1.8, |b| b.height);
        for dy in [height * 0.5, height * 0.9] {
            let c = cell(dy);
            if let Some(b) = blocks
                .get(&c)
                .filter(|b| delvewright_dsl::blockshape::hides(b.as_str()))
            {
                why.push(format!(
                    "it stands in a wall: `{}` at {c:?} is through its body",
                    b.as_str()
                ));
                break;
            }
        }
        let held = self.aloft
            || self.riding
            || [0.0, FOOTING].iter().any(|d| {
                blocks
                    .get(&cell(-d - 1e-3))
                    .is_some_and(|b| delvewright_dsl::blockshape::supports_body(b.as_str()))
            });
        if !held {
            why.push(format!(
                "it stands on air at {:?}: put it on the ground, or state `aloft`",
                self.pos
            ));
        }
        why
    }
}

/// Every item id a body's `equipment` and `item` carry.
fn items_of(c: &fastnbt_map::Compound) -> Vec<String> {
    let id = |v: &fastnbt::Value| match v {
        fastnbt::Value::Compound(i) => match i.get("id") {
            Some(fastnbt::Value::String(s)) => Some(namespaced(s)),
            _ => None,
        },
        _ => None,
    };
    let mut out: Vec<String> = c.get("item").and_then(id).into_iter().collect();
    if let Some(fastnbt::Value::Compound(eq)) = c.get("equipment") {
        out.extend(eq.values().filter_map(id));
    }
    out.sort();
    out
}

impl StagedAssembly {
    fn parts(&self, rigs: &BTreeMap<String, Result<Rig, String>>) -> Result<Vec<Entity>, String> {
        let rig = match rigs.get(&self.rig) {
            Some(Ok(r)) => r,
            Some(Err(e)) => return Err(format!("the rig does not read: {e}")),
            None => {
                return Err(format!(
                    "the library holds no such rig: {}",
                    list(rigs.keys().map(String::as_str))
                ));
            }
        };
        let clip = rig.clips.get(&self.clip).ok_or_else(|| {
            format!(
                "it has no clip `{}`: its clips are {}",
                self.clip,
                list(rig.clips.keys().map(String::as_str))
            )
        })?;
        let pose = held(clip, self.tick)?;
        let list3 =
            |v: [f64; 3]| fastnbt::Value::List(v.map(|x| fastnbt::Value::Float(x as f32)).to_vec());
        let list4 =
            |v: [f64; 4]| fastnbt::Value::List(v.map(|x| fastnbt::Value::Float(x as f32)).to_vec());
        rig.parts
            .iter()
            .zip(pose)
            .map(|(part, t)| {
                let t = t.faced(self.facing);
                let state = crate::compiler::placed::parse_snbt(&part.block_state_snbt())?;
                let c = fastnbt_map::Compound::from([
                    (
                        "id".to_string(),
                        fastnbt::Value::String("minecraft:block_display".into()),
                    ),
                    (
                        "Pos".to_string(),
                        fastnbt::Value::List(self.pos.map(fastnbt::Value::Double).to_vec()),
                    ),
                    ("block_state".to_string(), fastnbt_map::of(&state)),
                    (
                        "transformation".to_string(),
                        fastnbt::Value::Compound(fastnbt_map::Compound::from([
                            ("translation".to_string(), list3(t.translation)),
                            ("scale".to_string(), list3(t.scale)),
                            ("left_rotation".to_string(), list4(t.left_rotation)),
                            ("right_rotation".to_string(), list4(t.right_rotation)),
                        ])),
                    ),
                ]);
                Ok(Entity::from_nbt(&c).expect("an id and a position were written"))
            })
            .collect()
    }
}

/// A clip's pose at `tick`, counted from its first frame: held between two
/// frames as the client draws it on the way from one to the next. A clip that
/// loops goes round; one that does not has no moment past its last frame.
fn held(clip: &Clip, tick: f64) -> Result<Vec<Transform>, String> {
    let n = clip.frames.len();
    let at = tick / f64::from(clip.ticks_per_frame);
    let (i, f) = (at.floor() as usize, at.fract());
    let last = (n - 1) as f64 * f64::from(clip.ticks_per_frame);
    let (a, b) = if clip.looping {
        (i % n, (i + 1) % n)
    } else if tick > last {
        return Err(format!(
            "tick {tick} is past the clip's last frame, at tick {last}"
        ));
    } else {
        (i, (i + 1).min(n - 1))
    };
    Ok(clip.frames[a]
        .iter()
        .zip(&clip.frames[b])
        .map(|(a, b)| between(a, b, f))
        .collect())
}

/// The transform a fraction `f` of the way from `a` to `b`, as the client
/// interpolates a display's: the vectors straight, the quaternions by the
/// shorter arc.
fn between(a: &Transform, b: &Transform, f: f64) -> Transform {
    let v = |a: [f64; 3], b: [f64; 3]| std::array::from_fn(|i| a[i] + (b[i] - a[i]) * f);
    let q = |a: [f64; 4], b: [f64; 4]| {
        let g =
            |q: [f64; 4]| lumenwright::glam::DQuat::from_xyzw(q[0], q[1], q[2], q[3]).normalize();
        g(a).slerp(g(b), f).to_array()
    };
    if f == 0.0 {
        return a.clone();
    }
    Transform {
        translation: v(a.translation, b.translation),
        left_rotation: q(a.left_rotation, b.left_rotation),
        scale: v(a.scale, b.scale),
        right_rotation: q(a.right_rotation, b.right_rotation),
    }
}

/// The engine's tag as the renderer's.
mod fastnbt_map {
    use super::Nbt;

    pub type Compound = std::collections::HashMap<String, fastnbt::Value>;

    pub fn of(n: &Nbt) -> fastnbt::Value {
        use fastnbt::Value as V;
        match n {
            Nbt::Byte(v) => V::Byte(*v),
            Nbt::Short(v) => V::Short(*v),
            Nbt::Int(v) => V::Int(*v),
            Nbt::Long(v) => V::Long(*v),
            Nbt::Float(v) => V::Float(*v),
            Nbt::Double(v) => V::Double(*v),
            Nbt::Str(v) => V::String(v.clone()),
            Nbt::List(v) => V::List(v.iter().map(of).collect()),
            Nbt::Compound(v) => V::Compound(v.iter().map(|(k, v)| (k.clone(), of(v))).collect()),
            Nbt::ByteArray(v) => V::ByteArray(fastnbt::ByteArray::new(v.clone())),
            Nbt::IntArray(v) => V::IntArray(fastnbt::IntArray::new(v.clone())),
            Nbt::LongArray(v) => V::LongArray(fastnbt::LongArray::new(v.clone())),
        }
    }
}

/// Write the skins the staged bodies wear as a resource pack at `dir`; `None`
/// when they wear none.
pub fn write_pack<'a>(
    sets: impl Iterator<Item = &'a Set>,
    dir: &Path,
) -> std::io::Result<Option<PathBuf>> {
    let mut any = false;
    for (id, file) in sets.flat_map(|s| &s.skins) {
        let (ns, path) = id.split_once(':').expect("a stage skin's id is namespaced");
        let to = dir.join(format!("assets/{ns}/textures/{path}.png"));
        std::fs::create_dir_all(to.parent().expect("a file has a directory"))?;
        std::fs::copy(file, &to)?;
        any = true;
    }
    Ok(any.then(|| dir.to_path_buf()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rig() -> Rig {
        let at = |x: f64| Transform {
            translation: [x, 0.0, 0.0],
            left_rotation: [0.0, 0.0, 0.0, 1.0],
            scale: [1.0; 3],
            right_rotation: [0.0, 0.0, 0.0, 1.0],
        };
        serde_json::from_value(serde_json::json!({
            "rig_version": 1,
            "parts": [{"id": "cube", "kind": "block", "block": "minecraft:oak_log[axis=x]"}],
            "clips": {
                "once": {"ticks_per_frame": 4, "loop": false, "frames": [[at(0.0)], [at(2.0)]]},
                "round": {"ticks_per_frame": 4, "loop": true, "frames": [[at(0.0)], [at(2.0)]]},
            },
            "provenance": {"generator": "test", "source": "original", "spdx": "CC0-1.0"},
        }))
        .unwrap()
    }

    fn campaign(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("delvec-{name}-{}", std::process::id()));
        std::fs::create_dir_all(d.join(STAGE_SKINS)).unwrap();
        std::fs::write(d.join(STAGE_SKINS).join("guest.png"), b"png").unwrap();
        d
    }

    /// Stone at y 63 under open air, and a pillar of it at x 5.
    fn ground() -> BlockMap {
        let mut b = BlockMap::new();
        for x in -2..8 {
            b.insert([x, 63, 0], "minecraft:stone".into());
        }
        for y in 64..68 {
            b.insert([5, y, 0], "minecraft:stone".into());
        }
        b
    }

    fn set(name: &str, stage: serde_json::Value) -> Result<Set, String> {
        let stage: PictureStage = serde_json::from_value(stage).map_err(|e| e.to_string())?;
        stage.check()?;
        let rigs = BTreeMap::from([
            ("rig/cube".to_string(), Ok(rig())),
            ("rig/broken".to_string(), Err("no parts".to_string())),
        ]);
        stage
            .set(&Wardrobe {
                campaign: &campaign(name),
                namespace: "t",
                atmospheres: &["atmosphere/grey".to_string()],
                rigs: &rigs,
                blocks: &ground(),
            })
            .map_err(|w| w.join("\n"))
    }

    fn person(more: serde_json::Value) -> serde_json::Value {
        let mut b = serde_json::json!({
            "entity": "minecraft:mannequin", "pos": [0.5, 64.0, 0.5], "yaw": 90.0,
        });
        b.as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        serde_json::json!({ "bodies": [b] })
    }

    /// A body carries what the record says of it, in the renderer's terms.
    #[test]
    fn a_staged_body_is_handed_over_whole() {
        let s = set(
            "stage-whole",
            person(serde_json::json!({
                "skin": "guest",
                "nbt": "{equipment:{mainhand:{id:\"minecraft:honey_bottle\",count:1}}}",
                "joints": {"right_arm": [-90.0, 0.0, 10.0]},
                "head_yaw": 120.0, "riding": true, "swing": 0.5, "dying": 3.0, "angry": true,
                "using": 7.0, "walk": {"at": 2.0, "width": 0.6}, "pitch": 5.0,
            })),
        )
        .unwrap();
        let e = &s.bodies[0];
        assert_eq!((e.pos, e.yaw, e.pitch), ([0.5, 64.0, 0.5], 90.0, 5.0));
        let p = &e.posture;
        assert_eq!(p.joints["right_arm"].rotation, Some([-90.0, 0.0, 10.0]));
        assert_eq!((p.walk_position, p.walk_speed), (2.0, 0.6));
        assert_eq!((p.attack, p.dying, p.aggressive), (0.5, 3.0, true));
        assert_eq!((p.head_yaw, p.riding), (Some(120.0), true));
        assert_eq!(p.using.as_ref().unwrap().ticks, 7.0);
        assert!(e.nbt.contains_key("equipment"));
        let fastnbt::Value::Compound(profile) = &e.nbt["profile"] else {
            panic!("no profile")
        };
        assert_eq!(
            profile["texture"],
            fastnbt::Value::String("delvewright:stage/guest".into())
        );
        assert_eq!(s.skins.len(), 1);
    }

    /// Between two frames a rig is held between them; a clip that loops goes
    /// round, and one that does not has no moment past its end.
    #[test]
    fn an_assembly_is_held_at_its_tick() {
        let x = |clip: &str, tick: f64| {
            set(
                "stage-rig",
                serde_json::json!({"assemblies": [{
                    "rig": "rig/cube", "clip": clip, "tick": tick, "facing": "south",
                    "pos": [0.5, 64.0, 0.5],
                }]}),
            )
            .map(|s| {
                let fastnbt::Value::Compound(t) = &s.bodies[0].nbt["transformation"] else {
                    panic!()
                };
                let fastnbt::Value::List(v) = &t["translation"] else {
                    panic!()
                };
                v[0].clone()
            })
        };
        assert_eq!(x("once", 0.0), Ok(fastnbt::Value::Float(0.0)));
        assert_eq!(x("once", 1.0), Ok(fastnbt::Value::Float(0.5)));
        assert_eq!(x("once", 4.0), Ok(fastnbt::Value::Float(2.0)));
        assert_eq!(x("round", 5.0), Ok(fastnbt::Value::Float(1.5)));
        assert!(x("once", 4.5).unwrap_err().contains("past the clip's last"));
    }

    /// **Every reason a stage cannot be set** (`DW1197`), each by one edit of a
    /// stage that is set.
    #[test]
    fn what_cannot_be_staged_is_refused_with_its_reason() {
        assert!(set("stage-ok", person(serde_json::json!({}))).is_ok());
        let j = |v: serde_json::Value| person(v);
        let rig = |rig: &str, clip: &str, tick: f64| {
            serde_json::json!({"assemblies": [{"rig": rig, "clip": clip, "tick": tick,
                "facing": "south", "pos": [0.0, 64.0, 0.0]}]})
        };
        for (stage, says) in [
            (j(serde_json::json!({"pos": [5.5, 64.0, 0.5]})), "in a wall"),
            (j(serde_json::json!({"pos": [0.5, 66.0, 0.5]})), "on air"),
            (
                j(serde_json::json!({"joints": {"tail": [0.0, 0.0, 0.0]}})),
                "no joint `tail`",
            ),
            (
                j(serde_json::json!({"entity": "minecraft:nobody"})),
                "no body",
            ),
            (j(serde_json::json!({"skin": "nobody"})), "is in neither"),
            (
                j(serde_json::json!({"entity": "minecraft:zombie", "skin": "guest"})),
                "wears a `skin`",
            ),
            (
                j(serde_json::json!({"nbt": "{equipment:{head:{id:\"minecraft:crown\"}}}"})),
                "`minecraft:crown`",
            ),
            (
                j(serde_json::json!({"nbt": "{Pos:[0d,0d,0d]}"})),
                "states `Pos`",
            ),
            (j(serde_json::json!({"nbt": "{"})), "does not read"),
            (
                j(serde_json::json!({"swing": 1.5})),
                "`swing` 1.5 is outside",
            ),
            (
                j(serde_json::json!({"dying": 21.0})),
                "`dying` 21 is outside",
            ),
            (
                j(serde_json::json!({"walk": {"at": 0.0, "width": 2.0}})),
                "`walk.width` 2 is outside",
            ),
            (rig("rig/none", "once", 0.0), "no such rig"),
            (rig("rig/broken", "once", 0.0), "no parts"),
            (rig("rig/cube", "never", 0.0), "no clip `never`"),
            (rig("rig/cube", "once", -1.0), "no moment"),
            (
                serde_json::json!({"atmosphere": "atmosphere/none"}),
                "none of the campaign's",
            ),
            (
                serde_json::json!({"hide": [{"pos": [0.0, 0.0, 0.0], "radius": 0.0}]}),
                "leaves out nothing",
            ),
            (serde_json::json!({"lamp_face": -1.0}), "`lamp_face` -1"),
            (serde_json::json!({"lights": true}), "unknown field"),
        ] {
            let why = set("stage-refused", stage.clone()).err();
            assert!(
                why.as_deref().is_some_and(|w| w.contains(says)),
                "{stage} should be refused for {says:?}, and says {why:?}"
            );
        }
    }

    /// A body aloft or seated needs no ground, and one on a slab's half has it.
    #[test]
    fn a_body_aloft_or_seated_needs_no_ground() {
        for more in [
            serde_json::json!({"pos": [0.5, 66.0, 0.5], "aloft": true}),
            serde_json::json!({"pos": [0.5, 66.0, 0.5], "riding": true}),
            serde_json::json!({"pos": [0.5, 64.5, 0.5]}),
        ] {
            assert!(set("stage-aloft", person(more.clone())).is_ok(), "{more}");
        }
    }

    /// A display is staged as the game writes it, wherever it is put, in a wall
    /// too, and turned both ways; a part of a creature a campaign builds of
    /// displays and moves by its functions.
    #[test]
    fn a_display_hangs_where_it_is_put() {
        let d = |more: serde_json::Value| {
            person(more)["bodies"][0]
                .as_object()
                .map(|b| {
                    let mut b = b.clone();
                    b.insert("entity".into(), "block_display".into());
                    b.insert(
                        "nbt".into(),
                        "{block_state:{Name:\"minecraft:stone\"}}".into(),
                    );
                    serde_json::json!({ "bodies": [b] })
                })
                .unwrap()
        };
        for pos in [[0.5, 90.0, 0.5], [5.5, 64.0, 0.5]] {
            let s = set(
                "stage-display",
                d(serde_json::json!({"pos": pos, "pitch": -24.0})),
            )
            .unwrap();
            let e = &s.bodies[0];
            assert_eq!((e.pos, e.yaw, e.pitch), (pos, 90.0, -24.0));
            assert!(e.nbt.contains_key("block_state"));
        }
        let why = set(
            "stage-display-joint",
            d(serde_json::json!({"joints": {"head": [0.0, 0.0, 0.0]}})),
        )
        .err()
        .unwrap();
        assert!(why.contains("a display is one piece"), "{why}");
    }

    /// A row leaves out the bodies within its reach, of its kind when it names one.
    #[test]
    fn a_hidden_row_takes_what_it_names() {
        let h = |entity: Option<&str>| Hidden {
            entity: entity.map(str::to_string),
            pos: [0.0, 64.0, 0.0],
            radius: 2.0,
        };
        assert!(h(None).takes("minecraft:cat", [1.0, 64.0, 1.0]));
        assert!(!h(None).takes("minecraft:cat", [3.0, 64.0, 0.0]));
        assert!(h(Some("cat")).takes("minecraft:cat", [0.0, 64.0, 0.0]));
        assert!(!h(Some("cat")).takes("minecraft:mannequin", [0.0, 64.0, 0.0]));
    }

    /// An atmosphere of the campaign is its datapack's biome; one of the game's is itself.
    #[test]
    fn an_atmosphere_is_named_as_the_datapack_names_it() {
        let b = |a: &str| {
            set("stage-air", serde_json::json!({ "atmosphere": a }))
                .unwrap()
                .biome
                .unwrap()
        };
        assert_eq!(b("atmosphere/grey"), "t:atmosphere/grey");
        assert_eq!(b("minecraft:swamp"), "minecraft:swamp");
    }
}
