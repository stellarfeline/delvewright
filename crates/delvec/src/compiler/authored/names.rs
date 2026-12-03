//! **Names in authored content** (spec-0144 §4): a position is the
//! compiler's, solved from the seed, so authored content names things and never
//! holds a coordinate. A name is `{{<kind>:<id>}}`.
//!
//! | Kind | Id | Expands to |
//! |---|---|---|
//! | `pos` | a point anchor | `x y z` |
//! | `box` | a region anchor, an `area/…`, a `node/…` | `x1 y1 z1 x2 y2 z2`, the inclusive low corner then the high |
//! | `within` | what `box` takes | `x=…,dx=…,y=…,dy=…,z=…,dz=…` ([`box_selector_args`]) |
//! | `body` | `npc/…`, `actor/…`, `wave/…` | the selector the emitter aims an effect at that body with ([`body_name_selector`]), `limit=1` added for a name that stands for one body ([`body_expansion`], spec-0148 §8.2) |
//! | `own` | a path `content/` holds | `<ns>:<path>` |
//! | `score` | `flag/…`, `state/…`, `condition/…` | a holder and an objective ([`score_read`]) |
//! | `caught` | a `lethal/…` volume the content deals | the members it has caught ([`caught_selector`], spec-0148 §10) |
//!
//! Existence is judged at `delvec validate` ([`Offers`]), from the documents and
//! the prefab library; coordinates are substituted at `delvec build`
//! ([`expand`]). A name is recognised everywhere in an authored file, quoted
//! strings included ([`scan`]).

use std::collections::{BTreeMap, BTreeSet};

use delvewright_dsl::Campaign;

use crate::compiler::emit::{BodyName, body_name_selector, box_selector_args, caught_selector};
use crate::compiler::plan::{Plan, ResolvedAnchor, score_read};
use crate::compiler::registry::PrefabRegistry;

/// What a name names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub enum NameKind {
    /// A point anchor's point.
    Pos,
    /// A box's six integers.
    Box,
    /// A box as selector arguments.
    Within,
    /// A body's selector.
    Body,
    /// An id in the campaign's namespace.
    Own,
    /// The holder and objective the emitter reads a flag, a datum or a
    /// condition by.
    Score,
    /// The members a lethal volume the content deals has caught (spec-0148
    /// §10).
    Caught,
}

impl NameKind {
    /// Every kind, in the table's order.
    pub const ALL: [NameKind; 7] = [
        NameKind::Pos,
        NameKind::Box,
        NameKind::Within,
        NameKind::Body,
        NameKind::Own,
        NameKind::Score,
        NameKind::Caught,
    ];

    /// The kind as a name writes it.
    pub fn word(self) -> &'static str {
        match self {
            NameKind::Pos => "pos",
            NameKind::Box => "box",
            NameKind::Within => "within",
            NameKind::Body => "body",
            NameKind::Own => "own",
            NameKind::Score => "score",
            NameKind::Caught => "caught",
        }
    }

    /// The kind a name's text writes, or `None`.
    pub fn parse(word: &str) -> Option<NameKind> {
        NameKind::ALL.into_iter().find(|k| k.word() == word)
    }

    /// The shape the kind expands to, in words.
    pub fn shape(self) -> &'static str {
        match self {
            NameKind::Pos => "three integers `x y z`: a point",
            NameKind::Box => {
                "six integers `x1 y1 z1 x2 y2 z2`: a box's inclusive low corner, then its high"
            }
            NameKind::Within => "selector arguments `x=…,dx=…,y=…,dy=…,z=…,dz=…`: a box",
            NameKind::Body => "an entity selector of a body, through the tag the engine puts on it",
            NameKind::Own => "an id `<ns>:<path>` in the campaign's namespace",
            NameKind::Score => {
                "a score holder and an objective, two tokens: what `if score` and `scoreboard \
                 players get` take; read only, a flag is 1 once set"
            }
            NameKind::Caught => {
                "an entity selector of every member a lethal volume the content deals has caught \
                 this tick, through the tag the engine puts on them"
            }
        }
    }
}

/// One name in a text.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Name {
    /// What it names.
    pub kind: NameKind,
    /// The id it names.
    pub id: String,
    /// The byte range of `{{…}}` in the text.
    pub span: std::ops::Range<usize>,
    /// 1-based line of the opening `{{`.
    pub line: usize,
    /// 1-based column (in characters) of the opening `{{`.
    pub col: usize,
}

impl Name {
    /// The name as it is written.
    pub fn text(&self) -> String {
        written(self.kind, &self.id)
    }
}

/// A name as it is written.
pub fn written(kind: NameKind, id: &str) -> String {
    format!("{{{{{}:{id}}}}}", kind.word())
}

/// A `{{` that is not a name.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Malformed {
    /// 1-based line of the `{{`.
    pub line: usize,
    /// 1-based column of the `{{`.
    pub col: usize,
    /// What is wrong, in words.
    pub why: String,
}

/// The 1-based line and character column of byte offset `at` in `text`.
pub fn line_col(text: &str, at: usize) -> (usize, usize) {
    let before = &text[..at];
    let line = before.matches('\n').count() + 1;
    let col = before.rsplit('\n').next().map_or(0, |l| l.chars().count()) + 1;
    (line, col)
}

/// **Every name in `text`**, left to right, or the `{{` that is not one: an
/// opening `{{` with no `}}` on its line, or a kind outside the table.
pub fn scan(text: &str) -> Vec<Result<Name, Malformed>> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(rel) = text[from..].find("{{") {
        let start = from + rel;
        let (line, col) = line_col(text, start);
        let rest = &text[start + 2..];
        let line_end = rest.find('\n').unwrap_or(rest.len());
        let Some(close) = rest[..line_end].find("}}") else {
            out.push(Err(Malformed {
                line,
                col,
                why: "an opening `{{` with no `}}` closing it on its line".to_string(),
            }));
            from = start + 2;
            continue;
        };
        let inner = &rest[..close];
        let end = start + 2 + close + 2;
        from = end;
        let Some((word, id)) = inner.split_once(':') else {
            out.push(Err(Malformed {
                line,
                col,
                why: format!(
                    "`{{{{{inner}}}}}` names no kind: a name is `{{{{<kind>:<id>}}}}`, the kind one \
                     of {}",
                    kinds_list()
                ),
            }));
            continue;
        };
        let Some(kind) = NameKind::parse(word) else {
            out.push(Err(Malformed {
                line,
                col,
                why: format!(
                    "`{word}` is no kind of name; the kinds are {}",
                    kinds_list()
                ),
            }));
            continue;
        };
        out.push(Ok(Name {
            kind,
            id: id.to_string(),
            span: start..end,
            line,
            col,
        }));
    }
    out
}

fn kinds_list() -> String {
    NameKind::ALL
        .iter()
        .map(|k| format!("`{}`", k.word()))
        .collect::<Vec<_>>()
        .join(", ")
}

/// What a name the campaign offers names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    /// Its kind.
    pub kind: NameKind,
    /// Its id.
    pub id: String,
    /// Where the thing it names is declared: a document and pointer, or a
    /// prefab and an anchor, or a file under `content/`.
    pub declared: String,
}

impl Offer {
    /// The name as it is written.
    pub fn text(&self) -> String {
        written(self.kind, &self.id)
    }
}

/// **Every name a campaign offers**, at `delvec validate`: the rows `delvec
/// names` prints and the set a name in authored content resolves against.
#[derive(Clone, Debug, Default)]
pub struct Offers {
    rows: BTreeMap<String, Offer>,
    /// An anchor name `DW0142`'s authority cannot answer for here (a pool
    /// area, a site plan with no layout graph): a `pos`, `box` or `within`
    /// name of it is judged at the build.
    deferred_anchors: bool,
    /// Every anchor name the campaign provides, of any shape.
    anchors: BTreeSet<String>,
    ns: String,
    /// Each `score` id's expansion, from the one function the build expands by.
    scores: BTreeMap<String, String>,
    /// Every lethal volume the engine deals, by id: what a `caught` name of
    /// one is refused for in words of its own.
    engine_volumes: BTreeSet<String>,
}

/// **Every piece the campaign's areas may place**, sorted: each area's
/// `prefab` and every member of its `prefab_pool`.
pub fn campaign_prefabs(c: &Campaign, prefabs: &PrefabRegistry) -> Vec<String> {
    let mut prefab_ids: Vec<String> = Vec::new();
    for a in &c.world.content.areas {
        if let Some(p) = &a.prefab {
            prefab_ids.push(p.as_str().to_string());
        }
        if let Some(pool) = &a.prefab_pool
            && let Some(members) = prefabs.pool(pool.as_str())
        {
            prefab_ids.extend(members.iter().map(|m| m.prefab.clone()));
        }
    }
    prefab_ids.sort();
    prefab_ids.dedup();
    prefab_ids
}

/// **The entry clauses a point anchor offers** (spec-0148 §13): for each
/// piece that places `anchor` at a cell holding a block a member's act sets,
/// every clause that reads it as an entry atom, whole and ready to copy, with
/// the input and the hold in words. `blocks` holds the block each piece's
/// structure places at the anchor's cell, by piece. A block no act sets
/// offers none.
pub fn entry_rows(anchor: &str, blocks: &[String]) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for state in blocks {
        for (clause, e) in crate::compiler::condition::entry_clauses(anchor, state) {
            let words: Vec<String> = e
                .attained_by
                .iter()
                .map(|(input, hold)| {
                    let how = match input {
                        delvewright_dsl::blockshape::PlayerInput::Use => "set by a member's hand",
                        delvewright_dsl::blockshape::PlayerInput::Touch => {
                            "set by a body standing on it"
                        }
                        _ => "set by a member's arrow",
                    };
                    let lasts = match hold {
                        delvewright_dsl::blockshape::Hold::Stays => "stays".to_string(),
                        delvewright_dsl::blockshape::Hold::While => {
                            "holds while the body stays".to_string()
                        }
                        delvewright_dsl::blockshape::Hold::Lapses(t) => {
                            format!("lapses after {t} ticks")
                        }
                    };
                    format!("{how}, {lasts}")
                })
                .collect();
            if !out.iter().any(|(c, _)| *c == clause) {
                out.push((clause, words.join("; ")));
            }
        }
    }
    out
}

/// The shapes an anchor has, by what declares it.
#[derive(Default)]
struct Shapes {
    point: Option<String>,
    region: Option<String>,
}

impl Offers {
    /// The names `c` offers over the library `prefabs`, with `own` taken from
    /// the content paths `own` lists as `(path, file)`.
    pub fn of<'a>(
        c: &Campaign,
        prefabs: &PrefabRegistry,
        own: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> Offers {
        let vocab = delvewright_dsl::anchor_vocabulary(c, prefabs);
        let mut shapes: BTreeMap<String, Shapes> = BTreeMap::new();
        let mut note = |name: &str, region: bool, declared: String| {
            let s = shapes.entry(name.to_string()).or_default();
            let slot = if region { &mut s.region } else { &mut s.point };
            slot.get_or_insert(declared);
        };
        for (name, kind) in &vocab.kinds {
            note(
                name,
                *kind == delvewright_dsl::layout::StationKind::Gate,
                format!("site-plan.json, the anchor `{name}` the placement derives"),
            );
        }
        let prefab_ids = campaign_prefabs(c, prefabs);
        for pid in &prefab_ids {
            let Some(meta) = prefabs.get(pid) else {
                continue;
            };
            for (name, anchor) in &meta.anchors {
                let known = vocab.names.contains(name) || vocab.deferred;
                if known {
                    note(
                        name,
                        anchor.region.is_some(),
                        format!("prefab `{pid}`, anchor `{name}`"),
                    );
                }
            }
        }
        let mut rows = BTreeMap::new();
        let mut put = |kind: NameKind, id: &str, declared: String| {
            let o = Offer {
                kind,
                id: id.to_string(),
                declared,
            };
            rows.entry(o.text()).or_insert(o);
        };
        for (name, s) in &shapes {
            if let Some(d) = &s.point {
                put(NameKind::Pos, name, d.clone());
            }
            if let Some(d) = &s.region {
                put(NameKind::Box, name, d.clone());
                put(NameKind::Within, name, d.clone());
            }
        }
        for (i, a) in c.world.content.areas.iter().enumerate() {
            let d = format!("world.json /content/areas/{i}");
            put(NameKind::Box, a.id.as_str(), d.clone());
            put(NameKind::Within, a.id.as_str(), d);
        }
        if let Some(sp) = &c.site_plan {
            for (i, b) in sp.content.boxes.iter().enumerate() {
                let d = format!("site-plan.json /content/boxes/{i}");
                put(NameKind::Box, b.node.0.as_str(), d.clone());
                put(NameKind::Within, b.node.0.as_str(), d);
            }
        }
        for (i, n) in c.npcs.content.npcs.iter().enumerate() {
            put(
                NameKind::Body,
                n.id.as_str(),
                format!("npcs.json /content/npcs/{i}"),
            );
        }
        for (i, a) in c.quests.content.actors.iter().enumerate() {
            put(
                NameKind::Body,
                a.id.as_str(),
                format!("quests.json /content/actors/{i}"),
            );
        }
        for (i, w) in c.quests.content.waves.iter().enumerate() {
            put(
                NameKind::Body,
                w.id.as_str(),
                format!("quests.json /content/waves/{i}"),
            );
        }
        for (i, v) in c.quests.content.lethal_volumes.iter().enumerate() {
            if v.dealt_by == delvewright_dsl::DealtBy::Content {
                put(
                    NameKind::Caught,
                    v.id.as_str(),
                    format!("quests.json /content/lethal_volumes/{i}"),
                );
            }
        }
        for (path, file) in own {
            put(NameKind::Own, path, file.to_string());
        }
        let mut scores = BTreeMap::new();
        for flag in delvewright_dsl::produced_flags(c) {
            put(
                NameKind::Score,
                &flag,
                "a flag an effect, a dialogue option, a trap or a timed gate sets".to_string(),
            );
            scores.extend(score_read(c, &flag).map(|r| (flag, r)));
        }
        for (i, d) in c.quests.content.state.iter().enumerate() {
            put(
                NameKind::Score,
                d.id.as_str(),
                format!("quests.json /content/state/{i}"),
            );
            scores.extend(score_read(c, d.id.as_str()).map(|r| (d.id.as_str().to_string(), r)));
        }
        for (i, d) in c.quests.content.conditions.iter().enumerate() {
            put(
                NameKind::Score,
                d.id.as_str(),
                format!("quests.json /content/conditions/{i}"),
            );
            scores.extend(score_read(c, d.id.as_str()).map(|r| (d.id.as_str().to_string(), r)));
        }
        let engine_volumes = c
            .quests
            .content
            .lethal_volumes
            .iter()
            .filter(|v| v.dealt_by.is_engine())
            .map(|v| v.id.as_str().to_string())
            .collect();
        Offers {
            scores,
            engine_volumes,
            rows,
            deferred_anchors: vocab.deferred,
            anchors: shapes.into_keys().chain(vocab.names).collect(),
            ns: crate::compiler::plan::namespace_of(c),
        }
    }

    /// Every row, in ascending order of the name's text.
    pub fn rows(&self) -> impl Iterator<Item = &Offer> {
        self.rows.values()
    }

    /// **Whether a name resolves here**, and why not: an id that names nothing
    /// or a thing of another shape, with the nearest names offered.
    pub fn resolves(&self, kind: NameKind, id: &str) -> Result<(), String> {
        if self.rows.contains_key(&written(kind, id)) {
            return Ok(());
        }
        let anchorish = matches!(kind, NameKind::Pos | NameKind::Box | NameKind::Within);
        if anchorish
            && id.starts_with("anchor/")
            && self.deferred_anchors
            && !self.anchors.contains(id)
        {
            // A pool's draw, or a derivation with no graph: the build judges it.
            return Ok(());
        }
        if kind == NameKind::Caught && self.engine_volumes.contains(id) {
            return Err(format!(
                "`{id}` is a lethal volume the engine deals: the engine kills whatever enters it, \
                 so it keeps no members for content to harm. Declare `dealt_by: \"content\"` on \
                 the volume to deal its harm from the campaign's own lines"
            ));
        }
        let shaped: Vec<&str> = NameKind::ALL
            .iter()
            .filter(|k| **k != kind && self.rows.contains_key(&written(**k, id)))
            .map(|k| k.word())
            .collect();
        let why = if !shaped.is_empty() {
            format!(
                "`{id}` is offered as {}, not as `{}`: the kind states the shape and the object \
                 must have it",
                shaped
                    .iter()
                    .map(|w| format!("`{w}`"))
                    .collect::<Vec<_>>()
                    .join(" and "),
                kind.word()
            )
        } else {
            format!("the campaign offers no `{}` named `{id}`", kind.word())
        };
        Err(format!("{why}{}", self.nearest(kind, id)))
    }

    /// ". The nearest names it offers: …" for `kind`, or a sentence saying it
    /// offers none.
    fn nearest(&self, kind: NameKind, id: &str) -> String {
        let bare = id.rsplit('/').next().unwrap_or(id);
        let mut of_kind: Vec<&Offer> = self.rows.values().filter(|o| o.kind == kind).collect();
        if of_kind.is_empty() {
            return format!(
                ". It offers no `{}` name at all; `delvec names` lists what it offers",
                kind.word()
            );
        }
        of_kind.sort_by_key(|o| {
            let ob = o.id.rsplit('/').next().unwrap_or(&o.id);
            let shared = ob
                .chars()
                .zip(bare.chars())
                .take_while(|(a, b)| a == b)
                .count();
            (std::cmp::Reverse(shared), o.id.clone())
        });
        format!(
            ". The nearest it offers: {}; `delvec names` lists every one",
            of_kind
                .iter()
                .take(3)
                .map(|o| format!("`{}`", o.text()))
                .collect::<Vec<_>>()
                .join(", ")
        )
    }

    /// What a name stands as when the command-tree walk reads a line at
    /// validate, before any coordinate exists: a stand-in of its shape.
    pub fn stand_in(&self, kind: NameKind, id: &str) -> String {
        match kind {
            NameKind::Pos => "0 0 0".to_string(),
            NameKind::Box => "0 0 0 0 0 0".to_string(),
            NameKind::Within => box_selector_args([0; 3], [0; 3]),
            NameKind::Body => body_of(id).map_or_else(String::new, body_expansion),
            NameKind::Own => format!("{}:{id}", self.ns),
            // The expansion itself: its objective is under the engine's prefix,
            // so a store through it is `DW1150` to the one rule that exists.
            NameKind::Score => self.scores.get(id).cloned().unwrap_or_default(),
            NameKind::Caught => caught_of(id),
        }
    }
}

/// **What a name stands as on a line read before any coordinate exists**,
/// from the campaign alone: a stand-in of its shape, and for a `score` the
/// expansion itself ([`score_read`]); `None` for a body id of no body kind or
/// a `score` id of no score kind. The one stand-in [`Offers::stand_in`] and a
/// condition's clause ([`crate::compiler::condition`]) both read.
pub fn stand_in_of(c: &Campaign, kind: NameKind, id: &str) -> Option<String> {
    Some(match kind {
        NameKind::Pos => "0 0 0".to_string(),
        NameKind::Box => "0 0 0 0 0 0".to_string(),
        NameKind::Within => box_selector_args([0; 3], [0; 3]),
        NameKind::Body => body_expansion(body_of(id)?),
        NameKind::Own => format!("{}:{id}", crate::compiler::plan::namespace_of(c)),
        NameKind::Score => score_read(c, id)?,
        NameKind::Caught => {
            let v = c.quests.content.lethal_volumes.iter();
            let mut v = v.filter(|v| v.dealt_by == delvewright_dsl::DealtBy::Content);
            v.find(|v| v.id.as_str() == id)?;
            caught_of(id)
        }
    })
}

/// What a `caught` id expands to: the selector of the tag its volume's
/// membership keeps ([`caught_selector`]), from the id alone, so the name
/// stands the same before the plan exists as after.
fn caught_of(id: &str) -> String {
    caught_selector(&crate::compiler::plan::safe_local(id))
}

/// **What a `body` name expands to** (spec-0148 §8.2): the selector the
/// engine's own lines address the body by ([`body_name_selector`]), with
/// `limit=1` added where the name stands for one body — an NPC's or an
/// actor's — so it parses wherever the pinned tree takes one entity and still
/// reaches exactly that body. A wave's name stands for many and carries no
/// `limit`. The emitter's own lines are not changed: the `limit` is the
/// name's.
pub(crate) fn body_expansion(body: BodyName<'_>) -> String {
    let sel = body_name_selector(body);
    match body {
        BodyName::Npc(_) | BodyName::Actor(_) => match sel.strip_suffix(']') {
            Some(head) => format!("{head},limit=1]"),
            None => format!("{sel}[limit=1]"),
        },
        BodyName::Wave(_) => sel,
    }
}

/// The body a `body` id names, by its prefix.
pub(crate) fn body_of(id: &str) -> Option<BodyName<'_>> {
    if id.starts_with("npc/") {
        Some(BodyName::Npc(id))
    } else if id.starts_with("actor/") {
        Some(BodyName::Actor(id))
    } else if id.starts_with("wave/") {
        Some(BodyName::Wave(id))
    } else {
        None
    }
}

/// **The box a place name stands for in the built world** — an anchor's
/// region, an area, a site-plan box — or why it has none: what a `box` and a
/// `within` name expand to ([`expand`]), and where a `when` objective's place
/// atom stands (spec-0145 §5.2). The one resolution, read before the plan
/// exists as after.
pub fn place_box(
    campaign: &Campaign,
    areas: &[crate::compiler::plan::AreaPlacement],
    anchors: &crate::compiler::plan::AnchorTable,
    id: &str,
) -> Result<([i32; 3], [i32; 3]), String> {
    if id.starts_with("anchor/") {
        let hit = anchors.iter().find(|((_, n), _)| n == id);
        return match hit {
            Some((_, ResolvedAnchor::Gate { from, to, .. })) => Ok((
                std::array::from_fn(|i| from[i].min(to[i])),
                std::array::from_fn(|i| from[i].max(to[i])),
            )),
            Some(_) => Err(format!(
                "`{id}` resolves to a point in the built world, and a box is asked"
            )),
            None => Err(format!("no placed piece provides `{id}`")),
        };
    }
    crate::compiler::horizon::place_bounds_in(campaign, areas, id)
        .ok_or_else(|| format!("the built world places no `{id}`"))
}

/// **A name's expansion in the built world** (spec-0144 §4), or why it has
/// none there.
pub fn expand(plan: &Plan, kind: NameKind, id: &str) -> Result<String, String> {
    let three = |p: [i32; 3]| format!("{} {} {}", p[0], p[1], p[2]);
    let boxed = || place_box(plan.campaign, &plan.areas, &plan.anchors, id);
    match kind {
        NameKind::Pos => match plan.anchors.iter().find(|((_, n), _)| n == id) {
            Some((_, ResolvedAnchor::Point { pos, .. })) => Ok(three(*pos)),
            Some(_) => Err(format!(
                "`{id}` resolves to a region in the built world, and `pos` asks a point"
            )),
            None => Err(format!("no placed piece provides `{id}`")),
        },
        NameKind::Box => boxed().map(|(lo, hi)| format!("{} {}", three(lo), three(hi))),
        NameKind::Within => boxed().map(|(lo, hi)| box_selector_args(lo, hi)),
        NameKind::Body => body_of(id)
            .map(body_expansion)
            .ok_or_else(|| format!("`{id}` is no body")),
        NameKind::Own => Ok(format!("{}:{id}", plan.namespace)),
        NameKind::Score => score_read(plan.campaign, id)
            .ok_or_else(|| format!("`{id}` is none of a flag, a datum and a condition")),
        NameKind::Caught => plan
            .lethal_volumes
            .iter()
            .find(|v| v.id == id && v.dealt_by_content())
            .map(|v| caught_selector(&v.safe))
            .ok_or_else(|| format!("`{id}` is no lethal volume the content deals")),
    }
}

/// `text` with every name replaced by `with(name)`, and the names it replaced.
/// A malformed `{{` is left as it is: the caller has refused it already.
pub fn replace(text: &str, with: impl FnMut(&Name) -> String) -> (String, Vec<Name>) {
    let (out, placed) = replace_placed(text, with);
    (out, placed.into_iter().map(|p| p.name).collect())
}

/// A name, and the byte range its replacement takes in the replaced text.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Placed {
    /// The name as written.
    pub name: Name,
    /// Where its replacement lies in the text [`replace_placed`] returns.
    pub at: std::ops::Range<usize>,
}

/// [`replace`], with the range each replacement takes in the replaced text:
/// what tells a token a name stood for from one the author wrote.
pub fn replace_placed(text: &str, mut with: impl FnMut(&Name) -> String) -> (String, Vec<Placed>) {
    let mut out = String::with_capacity(text.len());
    let mut placed = Vec::new();
    let mut at = 0;
    for n in scan(text).into_iter().flatten() {
        out.push_str(&text[at..n.span.start]);
        let start = out.len();
        out.push_str(&with(&n));
        at = n.span.end;
        placed.push(Placed {
            at: start..out.len(),
            name: n,
        });
    }
    out.push_str(&text[at..]);
    (out, placed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_read_at_its_line_and_column() {
        let t = "say a\nsetblock {{pos:anchor/door}} stone {{own:x}}";
        let names: Vec<Name> = scan(t).into_iter().map(Result::unwrap).collect();
        assert_eq!(names.len(), 2);
        assert_eq!(names[0].kind, NameKind::Pos);
        assert_eq!(names[0].id, "anchor/door");
        assert_eq!((names[0].line, names[0].col), (2, 10));
        assert_eq!(names[1].text(), "{{own:x}}");
        let (r, _) = replace(t, |n| format!("<{}>", n.kind.word()));
        assert_eq!(r, "say a\nsetblock <pos> stone <own>");
    }

    #[test]
    fn a_brace_that_is_not_a_name_is_malformed() {
        let r = scan("say {{pos:anchor/a");
        assert!(matches!(&r[0], Err(m) if m.why.contains("no `}}`")));
        let r = scan("say {{spot:anchor/a}}");
        assert!(matches!(&r[0], Err(m) if m.why.contains("`spot` is no kind")));
        let r = scan("say {{nothing}}");
        assert!(matches!(&r[0], Err(m) if m.why.contains("names no kind")));
        assert!(scan("say { {not one} }").is_empty());
    }

    /// The emitter's selector of one body with the name's `limit=1` added.
    fn one_body(sel: &str) -> String {
        format!("{},limit=1]", sel.strip_suffix(']').unwrap())
    }

    /// **A `body` name agrees with the emitter's own selector for every body
    /// the gallery declares** (spec-0144 §4, acceptance 3; spec-0148 §8.2):
    /// each wave's name expands to the selector an effect aimed at it is
    /// written with, each actor's to the same with `limit=1`, and each NPC's to
    /// the highlight's spelling of its body with `limit=1`.
    #[test]
    fn every_gallery_body_name_is_the_emitters_selector() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../gallery");
        let loaded = crate::compiler::load::load_campaign_dir(&dir).expect("the gallery loads");
        let c = crate::compiler::load::parse_loaded(&loaded).expect("the gallery parses");
        let offers = Offers::default();
        let template: delvewright_dsl::QuestEffect =
            serde_json::from_value(serde_json::json!({"type": "campaign-complete"})).unwrap();
        let emitted = |aud: delvewright_dsl::EffectAudience| -> Vec<String> {
            let mut e = template.clone();
            e.audience = Some(aud);
            crate::compiler::emit::audience_bodies(&e)
                .unwrap()
                .into_iter()
                .map(body_name_selector)
                .collect()
        };
        let (mut actors, mut waves, mut npcs) = (0, 0, 0);
        for a in &c.quests.content.actors {
            actors += 1;
            let name = offers.stand_in(NameKind::Body, a.id.as_str());
            let emitted = emitted(delvewright_dsl::EffectAudience::Body(a.id.clone()));
            assert_eq!(vec![one_body(&emitted[0])], vec![name]);
        }
        for w in &c.quests.content.waves {
            waves += 1;
            let name = offers.stand_in(NameKind::Body, w.id.as_str());
            assert_eq!(
                vec![name],
                emitted(delvewright_dsl::EffectAudience::Wave(w.id.clone()))
            );
        }
        for n in &c.npcs.content.npcs {
            npcs += 1;
            assert_eq!(
                offers.stand_in(NameKind::Body, n.id.as_str()),
                format!(
                    "@e[tag=dw_npc_{},type=!minecraft:interaction,limit=1]",
                    crate::compiler::plan::safe_local(n.id.as_str())
                )
            );
        }
        println!(
            "body names held to the emitter's selector: {actors} actor(s), {waves} wave(s), \
             {npcs} NPC(s) the gallery declares"
        );
        assert!(
            actors > 0 && waves > 0 && npcs > 0,
            "binds to the gallery's bodies"
        );
    }

    /// **A one-body name carries `limit=1` and a wave's does not** (spec-0148
    /// §8.2), so an NPC's and an actor's name parse where the pinned tree takes
    /// one entity, and a wave's is refused there as many bodies.
    #[test]
    fn a_one_body_name_is_limited_to_one() {
        assert_eq!(
            body_of("npc/keeper").map(body_expansion).as_deref(),
            Some("@e[tag=dw_npc_keeper,type=!minecraft:interaction,limit=1]")
        );
        assert_eq!(
            body_of("actor/guard").map(body_expansion).as_deref(),
            Some("@e[tag=dw_actor_guard,limit=1]")
        );
        assert_eq!(
            body_of("wave/storm-1").map(body_expansion).as_deref(),
            Some("@e[tag=dw_wave_storm_1]")
        );
        let tree = crate::compiler::commands::CommandTree::pinned();
        for (body, parses) in [
            ("npc/keeper", true),
            ("actor/guard", true),
            ("wave/storm-1", false),
        ] {
            let sel = body_of(body).map(body_expansion).unwrap();
            let line = format!("ride {sel} dismount");
            assert_eq!(
                tree.parse_line(&line).is_ok(),
                parses,
                "`{line}`: a single-entity argument takes one body's name only"
            );
        }
    }

    #[test]
    fn a_body_name_is_the_emitters_selector() {
        assert_eq!(
            body_of("npc/keeper").map(body_name_selector).as_deref(),
            Some("@e[tag=dw_npc_keeper,type=!minecraft:interaction]")
        );
        assert_eq!(
            body_of("wave/storm-1").map(body_name_selector).as_deref(),
            Some("@e[tag=dw_wave_storm_1]")
        );
        assert!(body_of("thing/x").is_none());
    }

    /// spec-0148 §13: a `pos` row over a lever offers both of its clauses,
    /// with the input and the hold in words; a plate offers its pressed
    /// value; an iron door, a candle and stone offer none.
    #[test]
    fn a_pos_row_offers_the_entry_clauses_of_its_block() {
        let lever = entry_rows(
            "lever-a",
            &["minecraft:lever[face=wall,facing=north,powered=false]".to_string()],
        );
        println!("{lever:#?}");
        assert_eq!(
            lever,
            vec![
                (
                    "if block {{pos:lever-a}} minecraft:lever[powered=false]".to_string(),
                    "set by a member's hand, stays".to_string()
                ),
                (
                    "if block {{pos:lever-a}} minecraft:lever[powered=true]".to_string(),
                    "set by a member's hand, stays".to_string()
                ),
            ]
        );
        let plate = entry_rows("plate", &["minecraft:stone_pressure_plate".to_string()]);
        assert_eq!(
            plate,
            vec![(
                "if block {{pos:plate}} minecraft:stone_pressure_plate[powered=true]".to_string(),
                "set by a body standing on it, holds while the body stays".to_string()
            )]
        );
        for none in [
            "minecraft:iron_door[half=lower]",
            "minecraft:candle[lit=false]",
            "minecraft:stone",
        ] {
            assert_eq!(entry_rows("x", &[none.to_string()]), vec![], "{none}");
        }
    }
}
