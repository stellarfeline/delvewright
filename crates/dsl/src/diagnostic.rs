//! Diagnostics: the `--json` shape from spec-0002 and the stable `DW01xx` codes.
//!
//! # One cause, one line
//!
//! **A secondary whose premise is an already-reported primary is folded into
//! that primary or suppressed, and the line that survives says how many
//! dependants it stands for.** A refusal is the whole product at the moment an
//! author meets it, and N copies of one sentence is a count the reader has to
//! discount rather than information — worse, the copies come first and bury the
//! one line that is theirs to act on.
//!
//! Measured on a 24-place campaign: deleting `layout-graph.json` printed
//! `DW0824` (correct, one line) and then **`DW0842` twenty-four times**, once
//! per `details[]` row, each saying the plan resolves 0 boxes; shortening the
//! region by five courses printed **`DW0826` twenty-four times**, once per box,
//! for one number in one document.
//!
//! The rule has two shapes, and which one applies is decided by whether the
//! secondary still has anything of its own to say:
//!
//! 1. **Fold.** Every finding shares one cause and one repair, so they are one
//!    diagnostic naming all of them. The code is unchanged and still fires per
//!    item the moment the items differ — the folded arm is reachable only in the
//!    state that makes them identical. Instances: [`crate::quest::check::QUEST_NOT_EXPANDED`]
//!    when stage 5 is empty (`crate::validate`), `DW0842` at a zero box count
//!    (`compiler::detail`), `DW0826` when more than one thing leaves the region
//!    (`crate::siteplan`).
//! 2. **Defer.** The secondary is a real, separate finding whose NUMBER was
//!    measured against something already refused, so it keeps its own line and
//!    gains a clause naming what it is downstream of. Instances: `DW0818`'s
//!    clause when stage 5 declares no quests (`crate::layout`), and
//!    `crate::siteplan::refused_upstream` on every stage-6 verdict measured
//!    against a seam the site plan wrote and did not resolve.
//!
//! What the rule never does is drop a code's ability to refuse. Folding changes
//! how many lines say a thing, never whether the run stops: every fold above is
//! an error tier that still exits non-zero, and each has a test on both sides —
//! primary present, one line; primary absent, the secondary fires per item as
//! before.

use serde::{Deserialize, Serialize};

/// **Which exit status a hard failure carrying this code ends the run with.**
///
/// The question this answers, and the only question it answers: *when this code
/// is what stopped the run, does the process exit 2 or 3?*
///
/// * [`ExitTier::Analysis`] — **exit 2.** The compiler did its job and the
///   CONTENT is the defect: a quest nothing can reach, a room too dark to read,
///   a wave larger than the room it spawns in. The author fixes a campaign
///   document or a prefab; nothing about the engine is wrong.
/// * [`ExitTier::Build`] — **exit 3.** The compiler could not produce a tree it
///   is willing to stand behind: geometry, navigation, the solver, the emitted
///   call graph.
///
/// # Why it lives on the code and not at the call site
///
/// The tier is a property of the RULE — `DW0210` is an analysis-tier refusal
/// wherever it is raised — and it was nonetheless re-derived from the code's
/// SPELLING at three separate places in `delvec`'s `main`, each a copy of
/// `code.id().starts_with("DW02") || code == …` with three named exceptions
/// appended. Three copies of a rule is three chances to update two of them, and
/// the spelling is not the rule: `DW0312`, `DW0313` and `DW0342` are
/// analysis-tier codes whose numbers say otherwise, which is exactly why the
/// exceptions had to be written out by hand in the first place.
///
/// # What a code that never stops a build declares
///
/// Most codes are reported as a [`Diagnostic`] among their phase's findings, and
/// the PHASE decides the exit (`validate` exits 1, `analyze` exits 2). Such a
/// code declares [`ExitTier::Build`], and that is a statement rather than a
/// placeholder: it says that IF this rule ever refuses with a build under way,
/// it stops the build. That is precisely what the string-prefix predicate did
/// for every code it did not recognise, so the declaration is the behaviour,
/// written down where the rule is.
///
/// There is no `Default` and no constructor that leaves it unsaid — a new
/// code cannot be added without answering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum ExitTier {
    /// Exit 2: the content is the defect, not the build.
    Analysis,
    /// Exit 3: the compiler could not produce a tree.
    Build,
}

impl ExitTier {
    /// The process exit status this tier ends the run with.
    ///
    /// The numbers are the CLI's stable contract (`docs/reference/compiler.md`
    /// §1): `0` ok, `1` validation, `2` analysis, `3` build.
    pub const fn exit_status(self) -> u8 {
        match self {
            ExitTier::Analysis => 2,
            ExitTier::Build => 3,
        }
    }
}

/// A stable DW diagnostic code together with the exit tier it stops a run at
/// ([`ExitTier`]) and the kind of thing it judges ([`Kind`]).
///
/// A code is not a string that a check happens to quote; it is a rule with its
/// properties, and they travel with it to every site that raises it. Every
/// rule applies to every document the engine accepts (ADR-0024): there is one
/// `dsl_version`, so a code carries nothing about when it starts binding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct DwCode {
    id: &'static str,
    tier: ExitTier,
    kind: Kind,
}

impl DwCode {
    /// A rule, with the tier it exits at ([`ExitTier`]) and the kind it judges
    /// ([`Kind`]). There is no constructor that leaves either unsaid: a code
    /// cannot be added without both.
    pub const fn new(id: &'static str, tier: ExitTier, kind: Kind) -> DwCode {
        DwCode { id, tier, kind }
    }

    /// The stable code string (`DW0180`).
    pub const fn id(self) -> &'static str {
        self.id
    }

    /// Which exit status a hard failure carrying this code ends the run with.
    pub const fn exit_tier(self) -> ExitTier {
        self.tier
    }

    /// What this code judges, and so whether it refuses.
    pub const fn kind(self) -> Kind {
        self.kind
    }
}

impl Serialize for DwCode {
    /// Serializes as the bare code string: a `DwCode` in a JSON payload is the
    /// `&'static str` it replaced; the tier and the kind are compiler-internal.
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.id)
    }
}

impl<'de> Deserialize<'de> for DwCode {
    /// The code string [`Serialize`] writes, read back as the declaration
    /// that spells it (its tier and kind are that declaration's).
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let id = String::deserialize(d)?;
        code_of(&id).ok_or_else(|| {
            serde::de::Error::custom(format!("`{id}` is not a declared code with a tier"))
        })
    }
}

impl std::fmt::Display for DwCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.id)
    }
}

impl AsRef<str> for DwCode {
    fn as_ref(&self) -> &str {
        self.id
    }
}

impl PartialEq<DwCode> for String {
    fn eq(&self, other: &DwCode) -> bool {
        self == other.id
    }
}

impl PartialEq<String> for DwCode {
    fn eq(&self, other: &String) -> bool {
        self.id == other
    }
}

impl PartialEq<DwCode> for str {
    fn eq(&self, other: &DwCode) -> bool {
        self == other.id
    }
}

impl PartialEq<DwCode> for &str {
    fn eq(&self, other: &DwCode) -> bool {
        *self == other.id
    }
}

impl PartialEq<&str> for DwCode {
    fn eq(&self, other: &&str) -> bool {
        self.id == *other
    }
}

/// What a finding does to the run: computed from its code's [`Kind`] and the
/// intents the campaign declares, never chosen where the finding is raised
/// (spec-0151 §7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    /// It refuses: the run exits non-zero.
    Error,
    /// It reports: a row of the craft report, and the run goes on.
    Warning,
}

impl Severity {
    /// The word `--json` prints as `outcome`: `refuses` or `reports`.
    pub const fn outcome(self) -> &'static str {
        match self {
            Severity::Error => "refuses",
            Severity::Warning => "reports",
        }
    }
}

/// **The intents a campaign declares** (`world.intents`, spec-0151 §8): each
/// turns every `Report` code naming it into a refusal.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Intents(std::collections::BTreeSet<Intent>);

impl Intents {
    /// No intent declared.
    pub fn none() -> Self {
        Intents::default()
    }

    /// The intents a list declares.
    pub fn of<'a>(declared: impl IntoIterator<Item = &'a Intent>) -> Self {
        Intents(declared.into_iter().copied().collect())
    }

    /// Whether `intent` is declared. `Intent::None` never is.
    pub fn declares(&self, intent: Intent) -> bool {
        intent != Intent::None && self.0.contains(&intent)
    }

    /// The severity a finding of `kind` has under these intents: a refusing
    /// kind refuses, and a `Report` refuses when its intent is declared.
    pub fn severity(&self, kind: Kind) -> Severity {
        match kind {
            Kind::Report(i) if !self.declares(i) => Severity::Warning,
            _ => Severity::Error,
        }
    }

    /// The declared intents, in the vocabulary's order.
    pub fn iter(&self) -> impl Iterator<Item = Intent> + '_ {
        self.0.iter().copied()
    }
}

fn by_code() -> &'static std::collections::BTreeMap<&'static str, Declared> {
    static BY_CODE: std::sync::OnceLock<std::collections::BTreeMap<&'static str, Declared>> =
        std::sync::OnceLock::new();
    BY_CODE.get_or_init(|| DECLARED.iter().map(|d| (d.code, *d)).collect())
}

/// **The kind a code string declares**, read from the registry ([`declared`]).
/// `None` for a string no declaration spells.
pub fn kind_of(code: &str) -> Option<Kind> {
    by_code().get(code).map(|d| d.kind)
}

/// **The [`DwCode`] a code string declares, a bare code's included**: a
/// bare code (a verb's own, with its own exit table) is given the build
/// tier, the tier a refusal on the bench ends at.
pub fn code_on_bench(code: &str) -> Option<DwCode> {
    by_code()
        .get(code)
        .map(|d| DwCode::new(d.code, d.tier.unwrap_or(ExitTier::Build), d.kind))
}

/// **The [`DwCode`] a code string declares**, with its tier and kind, read
/// from the registry. `None` for a string no declaration spells, and for a
/// bare code, which has no tier.
pub fn code_of(code: &str) -> Option<DwCode> {
    by_code()
        .get(code)
        .and_then(|d| d.tier.map(|t| DwCode::new(d.code, t, d.kind)))
}

/// One diagnostic, serialized as one JSON object per line by `delvec --json`.
///
/// Field order: `code`, `severity`, `kind` (with its `claim` or `intent`),
/// `outcome`, `stage`, `path`, `message`. The severity is the code's kind's
/// ([`Intents::severity`]): raised, a finding refuses unless its kind is
/// `Report`; [`Diagnostic::under`] applies the campaign's declared intents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    /// Stable machine code, e.g. `DW0101`.
    pub code: String,
    severity: Severity,
    kind: Kind,
    /// The stage this diagnostic concerns (`world`, `npcs`, …), or empty.
    pub stage: String,
    /// JSON-pointer-ish location within the stage document.
    pub path: String,
    /// Human-readable explanation.
    pub message: String,
}

impl Serialize for Diagnostic {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut m = s.serialize_map(None)?;
        m.serialize_entry("code", &self.code)?;
        m.serialize_entry("severity", &self.severity)?;
        m.serialize_entry("kind", self.kind.name())?;
        if let Some(c) = self.kind.claim() {
            m.serialize_entry("claim", c.name())?;
        }
        if let Some(i) = self.kind.intent() {
            m.serialize_entry("intent", i.name())?;
        }
        m.serialize_entry("outcome", self.severity.outcome())?;
        m.serialize_entry("stage", &self.stage)?;
        m.serialize_entry("path", &self.path)?;
        m.serialize_entry("message", &self.message)?;
        m.end()
    }
}

impl<'de> Deserialize<'de> for Diagnostic {
    /// The shape [`Serialize`] writes: the kind is read back from the
    /// registry by the code, and the severity as written (spec-0151 §7).
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        struct Wire {
            code: String,
            severity: Severity,
            stage: String,
            path: String,
            message: String,
        }
        let w = Wire::deserialize(d)?;
        let kind = kind_of(&w.code).ok_or_else(|| {
            serde::de::Error::custom(format!("`{}` is not a declared code", w.code))
        })?;
        Ok(Diagnostic {
            code: w.code,
            severity: w.severity,
            kind,
            stage: w.stage,
            path: w.path,
            message: w.message,
        })
    }
}

impl Diagnostic {
    /// A finding under `code`. It refuses unless the code's kind is `Report`;
    /// the campaign's intents are applied by [`Diagnostic::under`].
    pub fn new(
        code: DwCode,
        stage: impl Into<String>,
        path: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Diagnostic {
            code: code.id().to_string(),
            severity: Intents::none().severity(code.kind()),
            kind: code.kind(),
            stage: stage.into(),
            path: path.into(),
            message: message.into(),
        }
    }

    /// Whether the finding refuses or reports.
    pub fn severity(&self) -> Severity {
        self.severity
    }

    /// What its code judges.
    pub fn kind(&self) -> Kind {
        self.kind
    }

    /// Whether it refuses.
    pub fn refuses(&self) -> bool {
        self.severity == Severity::Error
    }

    /// The finding under the campaign's declared `intents`: a report whose
    /// intent is declared refuses.
    #[must_use]
    pub fn under(mut self, intents: &Intents) -> Self {
        self.severity = intents.severity(self.kind);
        self
    }

    /// **Which of a run's two groups this line belongs in**, lowest first.
    ///
    /// The one authority on the order `delvec` prints in.
    #[must_use]
    pub fn group(&self) -> Group {
        match self.severity {
            Severity::Error => Group::Refusal,
            Severity::Warning => Group::Advisory,
        }
    }
}

/// Every finding of `diags` under the campaign's declared `intents`.
pub fn under_intents(diags: &mut [Diagnostic], intents: &Intents) {
    for d in diags {
        d.severity = intents.severity(d.kind);
    }
}

/// **What a code judges, and so what it does.** Every diagnostic code declares
/// one kind, in its own declaration; the kind alone decides whether the code
/// refuses or reports (spec-0151 §7).
///
/// | Kind | It judges | Outcome |
/// |---|---|---|
/// | `Validity` | an input: malformed, unresolved, unknown to the pinned game, not buildable as written, or not licensed to ship | refuses |
/// | `Danger` | content that acts on the server instead of the world, or reaches outside its own namespace | refuses |
/// | `Engine` | the engine's own output, or a tool's check of itself | refuses |
/// | `Protection` | harm a player cannot see or cannot avoid | refuses |
/// | `Claim` | a claim of ADR-0041 §1, or any intent a document declares | refuses |
/// | `Report` | a property no document declared | reports |
///
/// A `Claim` names its claim ([`Claim`]); a `Report` names the intent
/// ([`Intent`]) whose declaration makes it refuse, or `Intent::None`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// An input that is malformed, unresolved, unknown, unbuildable or unlicensed.
    Validity,
    /// Content that acts on the server instead of the world.
    Danger,
    /// The engine's own output, or a tool's check of itself.
    Engine,
    /// Harm a player cannot see or cannot avoid.
    Protection,
    /// A claim of ADR-0041 §1, or an intent a document declares.
    Claim(Claim),
    /// A property no document declared.
    Report(Intent),
}

impl Kind {
    /// The kind's name as the registry and the reference print it.
    pub const fn name(self) -> &'static str {
        match self {
            Kind::Validity => "validity",
            Kind::Danger => "danger",
            Kind::Engine => "engine",
            Kind::Protection => "protection",
            Kind::Claim(_) => "claim",
            Kind::Report(_) => "report",
        }
    }

    /// The six kind names, in the order the census prints them.
    pub const NAMES: [&'static str; 6] = [
        "validity",
        "danger",
        "engine",
        "protection",
        "claim",
        "report",
    ];

    /// Whether a finding of this kind refuses when no intent is declared:
    /// every kind but `Report`.
    pub const fn refuses(self) -> bool {
        !matches!(self, Kind::Report(_))
    }

    /// The claim a `Claim` names.
    pub const fn claim(self) -> Option<Claim> {
        match self {
            Kind::Claim(c) => Some(c),
            _ => None,
        }
    }

    /// The intent a `Report` names (`Intent::None` for a report no intent
    /// can make refuse).
    pub const fn intent(self) -> Option<Intent> {
        match self {
            Kind::Report(i) => Some(i),
            _ => None,
        }
    }
}

impl Serialize for Kind {
    /// `{"kind": "claim", "claim": "Reachable"}` flattened into the entry that
    /// carries it: the kind's name, plus the claim or the intent where there is
    /// one.
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut m = s.serialize_map(None)?;
        m.serialize_entry("kind", self.name())?;
        if let Some(c) = self.claim() {
            m.serialize_entry("claim", c.name())?;
        }
        if let Some(i) = self.intent() {
            m.serialize_entry("intent", i.name())?;
        }
        m.end()
    }
}

/// **The claim a `Claim` code rests on**: one of ADR-0041 §1's ten, or
/// `Declared` for an intent a field of a document states (a `lighting`
/// declaration, `"watch": "none"`, `learned: hidden`, a declared count).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum Claim {
    /// A place the story needs can be reached.
    Reachable,
    /// An act at a place can be performed.
    Performable,
    /// A gate can be satisfied.
    Attainable,
    /// Every quest, branch and ending finishes.
    Completable,
    /// A way stays closed until the story opens it.
    Shut,
    /// No place is entered and not left.
    Returnable,
    /// Harm is seen and can be avoided.
    Protected,
    /// A clue is presented before the step that rests on it.
    Told,
    /// A way is neither seen nor read about before it is revealed.
    Concealed,
    /// A named body is one body, where and when the story says.
    Present,
    /// An intent a field of a document states.
    Declared,
}

impl Claim {
    /// The claim's name as the registry prints it.
    pub const fn name(self) -> &'static str {
        match self {
            Claim::Reachable => "Reachable",
            Claim::Performable => "Performable",
            Claim::Attainable => "Attainable",
            Claim::Completable => "Completable",
            Claim::Shut => "Shut",
            Claim::Returnable => "Returnable",
            Claim::Protected => "Protected",
            Claim::Told => "Told",
            Claim::Concealed => "Concealed",
            Claim::Present => "Present",
            Claim::Declared => "declared",
        }
    }
}

/// **The vocabulary of intents** (spec-0151 §8): each states one property a
/// creator can want held, in a phrase; a campaign that declares one turns every
/// `Report` code naming it into a refusal. `None` is the report no intent can
/// make refuse. An intent has at least one code, and none spans two families.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum Intent {
    /// The report no declaration can turn into a refusal. A document cannot
    /// declare it.
    #[serde(skip)]
    #[schemars(skip)]
    None,
    /// Play happens in the light.
    PlayInLight,
    /// Every camera shot shows its scene cleanly: no clipping, no spin, no eye inside a block, no sight effect ending under it.
    ShotsRead,
    /// Every pixel a skin paints is one a player can see.
    SkinsShow,
    /// Every line of text fits where it is drawn.
    TextFits,
    /// Every translated row records the English it was made from.
    TranslationsTraced,
    /// Every task can be found.
    TasksFindable,
    /// Every rule that can punish the player is explained before it does.
    RulesExplained,
    /// Every press the player can make answers.
    PressesAnswer,
    /// Every name the player meets names one thing they have been introduced to.
    NamesIntroduced,
    /// Directions are given by places, not compass points.
    NoCompassWords,
    /// Every question an option asks is answered.
    DialogueAnswers,
    /// A harmless body that looks like a monster says so.
    HarmlessBodiesSpeak,
    /// Every boss fight shows a health bar.
    BossesBilled,
    /// A timed gate rewards timing, not luck.
    TimingNotLuck,
    /// The walk back from a rest point to its deepest beat is short.
    ShortRetry,
    /// An enemy no task requires can be walked around.
    OptionalElitesAvoidable,
    /// Every ambush leaves a way to fall back.
    FightsHaveRetreat,
    /// Every fight staged happens: its bodies live to fight and their blows land.
    FightsLand,
    /// Where there are bonfires, every class carries a flask.
    FlaskWithBonfire,
    /// Only named fights drop gear.
    NoGrind,
    /// A prize a fight drops is asked for after the fight.
    PrizesAfterFights,
    /// A boss does not come back at a rest.
    BossesStayDead,
    /// Every staged hazard, pulse and loop is met live on the main path.
    StagedThingsMet,
    /// Every quest leads to the ending.
    QuestsConverge,
    /// A character is seen to arrive and to leave.
    CastContinuity,
    /// Every character's whereabouts and business are written down for every quest.
    CastAccounted,
    /// A character says something new as the story moves.
    DialogueMovesOn,
    /// Every fork in the story is a declared branch.
    BranchesDeclared,
    /// Every story node says what happens in it.
    HappeningsWritten,
    /// No character acts after the story has them die or leave.
    StoryConsistent,
    /// A character the party talks to faces them.
    CastFacesParty,
    /// What the world is dressed with is what the player sees.
    DressingHolds,
    /// Every stair on a route faces its climb.
    StairsClimb,
    /// No piece shows a cut face to open air.
    WorldSeamless,
    /// Every way keeps its full width.
    WaysFullWidth,
    /// Every block rests on something.
    BlocksRest,
    /// Every body stands and moves as a body could.
    BodiesTrue,
    /// Bodies stand far enough apart to be aimed at one at a time.
    BodiesApart,
}

impl Intent {
    /// Every intent of the vocabulary, `None` excluded.
    pub const ALL: [Intent; 38] = [
        Intent::PlayInLight,
        Intent::ShotsRead,
        Intent::SkinsShow,
        Intent::TextFits,
        Intent::TranslationsTraced,
        Intent::TasksFindable,
        Intent::RulesExplained,
        Intent::PressesAnswer,
        Intent::NamesIntroduced,
        Intent::NoCompassWords,
        Intent::DialogueAnswers,
        Intent::HarmlessBodiesSpeak,
        Intent::BossesBilled,
        Intent::TimingNotLuck,
        Intent::ShortRetry,
        Intent::OptionalElitesAvoidable,
        Intent::FightsHaveRetreat,
        Intent::FightsLand,
        Intent::FlaskWithBonfire,
        Intent::NoGrind,
        Intent::PrizesAfterFights,
        Intent::BossesStayDead,
        Intent::StagedThingsMet,
        Intent::QuestsConverge,
        Intent::CastContinuity,
        Intent::CastAccounted,
        Intent::DialogueMovesOn,
        Intent::BranchesDeclared,
        Intent::HappeningsWritten,
        Intent::StoryConsistent,
        Intent::CastFacesParty,
        Intent::DressingHolds,
        Intent::StairsClimb,
        Intent::WorldSeamless,
        Intent::WaysFullWidth,
        Intent::BlocksRest,
        Intent::BodiesTrue,
        Intent::BodiesApart,
    ];

    /// The kebab-case name a document spells it with (`none` for `None`).
    pub const fn name(self) -> &'static str {
        match self {
            Intent::None => "none",
            Intent::PlayInLight => "play-in-light",
            Intent::ShotsRead => "shots-read",
            Intent::SkinsShow => "skins-show",
            Intent::TextFits => "text-fits",
            Intent::TranslationsTraced => "translations-traced",
            Intent::TasksFindable => "tasks-findable",
            Intent::RulesExplained => "rules-explained",
            Intent::PressesAnswer => "presses-answer",
            Intent::NamesIntroduced => "names-introduced",
            Intent::NoCompassWords => "no-compass-words",
            Intent::DialogueAnswers => "dialogue-answers",
            Intent::HarmlessBodiesSpeak => "harmless-bodies-speak",
            Intent::BossesBilled => "bosses-billed",
            Intent::TimingNotLuck => "timing-not-luck",
            Intent::ShortRetry => "short-retry",
            Intent::OptionalElitesAvoidable => "optional-elites-avoidable",
            Intent::FightsHaveRetreat => "fights-have-retreat",
            Intent::FightsLand => "fights-land",
            Intent::FlaskWithBonfire => "flask-with-bonfire",
            Intent::NoGrind => "no-grind",
            Intent::PrizesAfterFights => "prizes-after-fights",
            Intent::BossesStayDead => "bosses-stay-dead",
            Intent::StagedThingsMet => "staged-things-met",
            Intent::QuestsConverge => "quests-converge",
            Intent::CastContinuity => "cast-continuity",
            Intent::CastAccounted => "cast-accounted",
            Intent::DialogueMovesOn => "dialogue-moves-on",
            Intent::BranchesDeclared => "branches-declared",
            Intent::HappeningsWritten => "happenings-written",
            Intent::StoryConsistent => "story-consistent",
            Intent::CastFacesParty => "cast-faces-party",
            Intent::DressingHolds => "dressing-holds",
            Intent::StairsClimb => "stairs-climb",
            Intent::WorldSeamless => "world-seamless",
            Intent::WaysFullWidth => "ways-full-width",
            Intent::BlocksRest => "blocks-rest",
            Intent::BodiesTrue => "bodies-true",
            Intent::BodiesApart => "bodies-apart",
        }
    }

    /// The family of craft the intent belongs to; `None` belongs to none.
    pub const fn family(self) -> &'static str {
        match self {
            Intent::None => "",
            Intent::PlayInLight => "light, sight and pictures",
            Intent::ShotsRead => "light, sight and pictures",
            Intent::SkinsShow => "light, sight and pictures",
            Intent::TextFits => "text, telling and guidance",
            Intent::TranslationsTraced => "text, telling and guidance",
            Intent::TasksFindable => "text, telling and guidance",
            Intent::RulesExplained => "text, telling and guidance",
            Intent::PressesAnswer => "text, telling and guidance",
            Intent::NamesIntroduced => "text, telling and guidance",
            Intent::NoCompassWords => "text, telling and guidance",
            Intent::DialogueAnswers => "text, telling and guidance",
            Intent::HarmlessBodiesSpeak => "text, telling and guidance",
            Intent::BossesBilled => "text, telling and guidance",
            Intent::TimingNotLuck => "encounter patterns and tuning",
            Intent::ShortRetry => "encounter patterns and tuning",
            Intent::OptionalElitesAvoidable => "encounter patterns and tuning",
            Intent::FightsHaveRetreat => "encounter patterns and tuning",
            Intent::FightsLand => "encounter patterns and tuning",
            Intent::FlaskWithBonfire => "encounter patterns and tuning",
            Intent::NoGrind => "encounter patterns and tuning",
            Intent::PrizesAfterFights => "encounter patterns and tuning",
            Intent::BossesStayDead => "encounter patterns and tuning",
            Intent::StagedThingsMet => "encounter patterns and tuning",
            Intent::QuestsConverge => "story coherence, cast and branches",
            Intent::CastContinuity => "story coherence, cast and branches",
            Intent::CastAccounted => "story coherence, cast and branches",
            Intent::DialogueMovesOn => "story coherence, cast and branches",
            Intent::BranchesDeclared => "story coherence, cast and branches",
            Intent::HappeningsWritten => "story coherence, cast and branches",
            Intent::StoryConsistent => "story coherence, cast and branches",
            Intent::CastFacesParty => "story coherence, cast and branches",
            Intent::DressingHolds => "world-building craft",
            Intent::StairsClimb => "world-building craft",
            Intent::WorldSeamless => "world-building craft",
            Intent::WaysFullWidth => "world-building craft",
            Intent::BlocksRest => "world-building craft",
            Intent::BodiesTrue => "bodies that are not click targets",
            Intent::BodiesApart => "bodies that are not click targets",
        }
    }

    /// The one property the intent states, as a phrase a creator can read.
    pub const fn property(self) -> &'static str {
        match self {
            Intent::None => "",
            Intent::PlayInLight => "play happens in the light",
            Intent::ShotsRead => {
                "every camera shot shows its scene cleanly: no clipping, no spin, no eye inside a block, no sight effect ending under it"
            }
            Intent::SkinsShow => "every pixel a skin paints is one a player can see",
            Intent::TextFits => "every line of text fits where it is drawn",
            Intent::TranslationsTraced => {
                "every translated row records the English it was made from"
            }
            Intent::TasksFindable => "every task can be found",
            Intent::RulesExplained => {
                "every rule that can punish the player is explained before it does"
            }
            Intent::PressesAnswer => "every press the player can make answers",
            Intent::NamesIntroduced => {
                "every name the player meets names one thing they have been introduced to"
            }
            Intent::NoCompassWords => "directions are given by places, not compass points",
            Intent::DialogueAnswers => "every question an option asks is answered",
            Intent::HarmlessBodiesSpeak => "a harmless body that looks like a monster says so",
            Intent::BossesBilled => "every boss fight shows a health bar",
            Intent::TimingNotLuck => "a timed gate rewards timing, not luck",
            Intent::ShortRetry => "the walk back from a rest point to its deepest beat is short",
            Intent::OptionalElitesAvoidable => "an enemy no task requires can be walked around",
            Intent::FightsHaveRetreat => "every ambush leaves a way to fall back",
            Intent::FightsLand => {
                "every fight staged happens: its bodies live to fight and their blows land"
            }
            Intent::FlaskWithBonfire => "where there are bonfires, every class carries a flask",
            Intent::NoGrind => "only named fights drop gear",
            Intent::PrizesAfterFights => "a prize a fight drops is asked for after the fight",
            Intent::BossesStayDead => "a boss does not come back at a rest",
            Intent::StagedThingsMet => {
                "every staged hazard, pulse and loop is met live on the main path"
            }
            Intent::QuestsConverge => "every quest leads to the ending",
            Intent::CastContinuity => "a character is seen to arrive and to leave",
            Intent::CastAccounted => {
                "every character's whereabouts and business are written down for every quest"
            }
            Intent::DialogueMovesOn => "a character says something new as the story moves",
            Intent::BranchesDeclared => "every fork in the story is a declared branch",
            Intent::HappeningsWritten => "every story node says what happens in it",
            Intent::StoryConsistent => "no character acts after the story has them die or leave",
            Intent::CastFacesParty => "a character the party talks to faces them",
            Intent::DressingHolds => "what the world is dressed with is what the player sees",
            Intent::StairsClimb => "every stair on a route faces its climb",
            Intent::WorldSeamless => "no piece shows a cut face to open air",
            Intent::WaysFullWidth => "every way keeps its full width",
            Intent::BlocksRest => "every block rests on something",
            Intent::BodiesTrue => "every body stands and moves as a body could",
            Intent::BodiesApart => "bodies stand far enough apart to be aimed at one at a time",
        }
    }

    /// Whether a new campaign's `world.json` is handed the intent: the ones a player would be stuck or lost without.
    pub const fn handed_by_default(self) -> bool {
        matches!(self, Intent::PlayInLight | Intent::TasksFindable)
    }
}

/// **The order a run's diagnostics are printed in**, and the labels they are
/// printed under.
///
/// Author-actionable first, then everything that only reports. Measured on
/// every site-plan run before this existed: four to six paragraphs saying "this
/// is fine", ahead of the one line the author was there to act on.
///
/// Ordering only — nothing is dropped, and every code that reported before
/// reports now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Group {
    /// A hard rejection. Yours to act on.
    Refusal,
    /// A line that refuses nothing: a measurement, or a verdict that depends on
    /// something outside the documents.
    Advisory,
}

impl Group {
    /// The heading this group is printed under, with `n` lines in it.
    #[must_use]
    pub fn heading(self, n: usize) -> String {
        match self {
            Group::Refusal => format!("-- {n} refusal(s): these are yours to act on"),
            Group::Advisory => format!("-- {n} advisory(ies)"),
        }
    }
}

#[doc(hidden)]
pub use linkme as __linkme;

/// **Every DW code this binary declares**, one entry per [`dw_code!`]
/// declaration, gathered by the linker from wherever the declaration sits.
///
/// The declarations are the one authority: a code is declared by writing it
/// inside `dw_code!`, and that same act registers it, so there is no list to
/// keep beside them. `delvec codes` prints this registry, and
/// `tools/ci/check-dw-codes.py --delvec` holds it equal to the declarations the
/// source spells, in both directions.
#[linkme::distributed_slice]
pub static DECLARED: [Declared];

/// One registered declaration: the code, the constant that names it, and the
/// properties the code carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Declared {
    /// The code string (`DW0944`).
    pub code: &'static str,
    /// The exit tier, or `None` for a bare `&str` code — one raised by a verb
    /// outside the campaign pipeline (`prefab`, `schem`, `render`, the view
    /// arms), whose own exit table decides.
    pub tier: Option<ExitTier>,
    /// What the code judges, and so whether it refuses — every code, bare or not.
    #[serde(flatten)]
    pub kind: Kind,
    /// The constant's name.
    pub name: &'static str,
    /// The module that declares it.
    pub module: &'static str,
}

impl Declared {
    #[doc(hidden)]
    pub const fn coded(name: &'static str, module: &'static str, code: DwCode) -> Declared {
        Declared {
            code: code.id,
            tier: Some(code.tier),
            kind: code.kind,
            name,
            module,
        }
    }

    #[doc(hidden)]
    pub const fn bare(
        name: &'static str,
        module: &'static str,
        code: &'static str,
        kind: Kind,
    ) -> Declared {
        Declared {
            code,
            tier: None,
            kind,
            name,
            module,
        }
    }
}

/// The registry in a stable order — by code, then module, then name — because
/// the linker's order is the link order and promises nothing.
#[must_use]
pub fn declared() -> Vec<Declared> {
    let mut all: Vec<Declared> = DECLARED.iter().copied().collect();
    all.sort_by(|a, b| (a.code, a.module, a.name).cmp(&(b.code, b.module, b.name)));
    all
}

/// **Declare a DW code** — the only way to. Expands to the constant as written
/// and registers it in [`DECLARED`]:
///
/// ```text
/// dw_code! {
///     /// What the rule refuses.
///     pub const <NAME>: DwCode = DwCode::new("<code>", ExitTier::<tier>, Kind::<kind>);
/// }
/// dw_code! { pub const <NAME>: &str = bare("<code>", Kind::<kind>); }
/// ```
///
/// `<kind>` is `Validity`, `Danger`, `Engine`, `Protection`, `Claim(Claim::<claim>)`
/// or `Report(Intent::<intent>)` — see [`Kind`]. The macro resolves `Kind`,
/// `Claim` and `Intent` itself, so a declaring module imports nothing for them.
/// A code cannot be declared without its kind.
///
/// The declaration inside the braces is spelled the way
/// `tools/ci/check-dw-codes.py`'s `CONST_RE` reads it, so the source reading
/// and the binary's registry are two readings of one text.
#[macro_export]
macro_rules! dw_code {
    (
        $(#[$meta:meta])*
        $vis:vis const $name:ident : DwCode = DwCode::new(
            $id:literal, ExitTier::$tier:ident, Kind::$kind:ident $(($ns:ident :: $arg:ident))?
        );
    ) => {
        $(#[$meta])*
        // `DwCode` and `ExitTier` resolve where the declaration is written, as
        // they did before it was wrapped: the declaring module imports them.
        $vis const $name: DwCode = DwCode::new(
            $id,
            ExitTier::$tier,
            $crate::diagnostic::Kind::$kind $(($crate::diagnostic::$ns::$arg))?,
        );
        const _: () = {
            #[$crate::diagnostic::__linkme::distributed_slice($crate::diagnostic::DECLARED)]
            #[linkme(crate = $crate::diagnostic::__linkme)]
            static DECLARED_CODE: $crate::diagnostic::Declared =
                $crate::diagnostic::Declared::coded(stringify!($name), module_path!(), $name);
        };
    };
    (
        $(#[$meta:meta])*
        $vis:vis const $name:ident : &str = bare(
            $id:literal, Kind::$kind:ident $(($ns:ident :: $arg:ident))?
        );
    ) => {
        $(#[$meta])*
        $vis const $name: &str = $id;
        const _: () = {
            #[$crate::diagnostic::__linkme::distributed_slice($crate::diagnostic::DECLARED)]
            #[linkme(crate = $crate::diagnostic::__linkme)]
            static DECLARED_CODE: $crate::diagnostic::Declared =
                $crate::diagnostic::Declared::bare(
                    stringify!($name),
                    module_path!(),
                    $id,
                    $crate::diagnostic::Kind::$kind $(($crate::diagnostic::$ns::$arg))?,
                );
        };
    };
}

/// The stable validation diagnostic codes (catalogued in
/// `docs/reference/compiler.md` §5).
///
/// Every entry is a [`DwCode`], so every entry states its exit tier — there is
/// no way to add one that does not.
pub mod codes {
    use super::{DwCode, ExitTier};

    crate::dw_code! {
        /// Document does not conform to its stage schema (unknown field / wrong type).
        pub const SCHEMA: DwCode = DwCode::new("DW0100", ExitTier::Build, Kind::Validity);
    }
    crate::dw_code! {
        /// Unsupported `dsl_version`.
        pub const DSL_VERSION: DwCode = DwCode::new("DW0102", ExitTier::Build, Kind::Validity);
    }
    crate::dw_code! {
        /// Malformed id syntax (kebab-case / prefix).
        pub const ID_SYNTAX: DwCode = DwCode::new("DW0110", ExitTier::Build, Kind::Validity);
    }
    crate::dw_code! {
        /// Duplicate id within its namespace.
        pub const ID_DUPLICATE: DwCode = DwCode::new("DW0111", ExitTier::Build, Kind::Validity);
    }
    crate::dw_code! {
        /// Dangling reference: an id ref does not resolve.
        pub const DANGLING_REF: DwCode = DwCode::new("DW0112", ExitTier::Build, Kind::Validity);
    }
    crate::dw_code! {
        /// Anchor not provided by the area's bound prefab.
        pub const ANCHOR_UNRESOLVED: DwCode = DwCode::new("DW0142", ExitTier::Build, Kind::Validity);
    }
    crate::dw_code! {
        /// Item id not in the pinned 1.21.11 registry.
        pub const ITEM_UNKNOWN: DwCode = DwCode::new("DW0143", ExitTier::Build, Kind::Validity);
    }
    crate::dw_code! {
        /// (spec-0021) A `loot` declaration carries more stacks than the container
        /// it fills has slots.
        pub const LOOT_TOO_MANY_ITEMS: DwCode = DwCode::new("DW0432", ExitTier::Build, Kind::Validity);
    }
    crate::dw_code! {
        /// (v0.3) A `kill` objective or `spawn-wave` effect references a `wave/<id>`
        /// not declared in the stage-5 `waves` section (dangling wave reference).
        pub const WAVE_UNKNOWN: DwCode = DwCode::new("DW0170", ExitTier::Build, Kind::Validity);
    }
    crate::dw_code! {
        /// (v0.3) A `requires_flags` entry references a `flag/<id>` that no `set-flag`
        /// effect ever produces (dangling flag reference).
        pub const FLAG_UNKNOWN: DwCode = DwCode::new("DW0172", ExitTier::Build, Kind::Validity);
    }
    crate::dw_code! {
        /// (spec-0067) An `equipment` piece is declared where the pinned game will
        /// not show it on that body: the body's entity type draws no such piece in
        /// that slot, the item declares a different slot, or the item's allowed
        /// entities exclude the body. One code, three shapes in one message.
        /// Validation-tier (exit 1).
        pub const EQUIPMENT_UNSHOWN: DwCode = DwCode::new("DW0898", ExitTier::Build, Kind::Validity);
    }
    crate::dw_code! {
        /// (spec-0073 §8.1) **A health bar over a body whose health cannot move**:
        /// an actor declaring `health_bar` that is not `vulnerable` and that no
        /// `unleash-actor` names, so the only body the bar could ever read is an
        /// invulnerable puppet. Validation-tier (exit 1).
        pub const HEALTH_BAR_STILL: DwCode = DwCode::new("DW0909", ExitTier::Build, Kind::Claim(Claim::Declared));
    }
    crate::dw_code! {
        /// (spec-0073 §8.2) **A health bar with nothing to title it**: no `title`
        /// (or a blank one), and the fight has no single name of its own — a wave of
        /// two entries or more, or a body with no `name`. Validation-tier (exit 1).
        pub const HEALTH_BAR_UNTITLED: DwCode = DwCode::new("DW0910", ExitTier::Build, Kind::Validity);
    }
    crate::dw_code! {
        /// (spec-0073 §8.4) **Advisory: a fight billed `boss` declares no
        /// `health_bar`.** Warning tier, never blocking — the build proceeds. Fires
        /// for `boss` only, on a wave or an actor alike; `elite` and `ordinary` are
        /// never named by it.
        pub const HEALTH_BAR_ADVISED: DwCode = DwCode::new("DW0912", ExitTier::Build, Kind::Report(Intent::BossesBilled));
    }
    crate::dw_code! {
        /// (spec-0074 §8.1) **An `on_kill` bundle on a body no player can be credited
        /// with killing**: on a wave no beat spawns (it resolves no area, so it has
        /// no bodies and no kill machinery), or on an actor no `unleash-actor` names
        /// that is not `vulnerable` (its body is `Invulnerable` for the whole delve).
        /// A declaration nothing can exercise is refused. Validation-tier (exit 1).
        pub const ON_KILL_UNREACHABLE: DwCode = DwCode::new("DW0913", ExitTier::Build, Kind::Claim(Claim::Declared));
    }
    crate::dw_code! {
        /// (spec-0081 §6) **A celestial time whose shape states nothing a sky can
        /// show.** One rule about one value's shape, four ways to break it: the
        /// object names neither or both of `sun` / `moon`; it states a `phase` where
        /// the moon is below the horizon; `world.time` states no `phase` where the
        /// moon is up; a `set-time`, a design row or a camera states the phase the
        /// world already declares. Validation-tier (exit 1). Prescription: name one
        /// body, remove the phase nobody can see, state the phase the party sees, or
        /// remove the restated phase.
        pub const CELESTIAL_TIME: DwCode = DwCode::new("DW0931", ExitTier::Build, Kind::Validity);
    }
    crate::dw_code! {
        /// (spec-0122 §7.2) **A test level that carries a design record.**
        /// `world.json` `test_level: true` declares a level built to try
        /// something, with no approved design; a `design.json` beside it is an
        /// approved design, so the campaign states two authorities for one
        /// design. Validation-tier (exit 1). Prescription: drop one — the
        /// declaration, or the record.
        pub const TEST_LEVEL_WITH_DESIGN: DwCode = DwCode::new("DW1061", ExitTier::Build, Kind::Validity);
    }
    crate::dw_code! {
        /// (spec-0088) **A gate that cannot stage a lethal volume.** Two shapes,
        /// refused at the document where they are entered:
        ///
        /// * **`when: {}`** — a stage with no term. An always-live volume is
        ///   spelled by leaving `when` out; an empty gate says nothing and is not
        ///   a stage.
        /// * **A `requires_state` term on a `player`-scoped datum.** A volume's
        ///   liveness is a fact about the place, so its gate is a fact about the
        ///   party: a term one player satisfies and another does not would be a
        ///   pit that kills one body and spares the one beside it, and the sweep's
        ///   entity half has no player to read a per-player score from.
        ///
        /// The remedy is to leave `when` out, or to name a flag or a `party`
        /// datum. Raised by [`crate::validate`] with no world built.
        pub const LETHAL_STAGE_GATE: DwCode = DwCode::new("DW0953", ExitTier::Build, Kind::Validity);
    }
    crate::dw_code! {
        /// (v0.3) A wave mob `entity` is not a known vanilla entity id. (Item-id
        /// checks for `collect.item`, `interact.requires_item` and `give-item.item`
        /// reuse [`ITEM_UNKNOWN`] / `DW0143`.)
        pub const ENTITY_UNKNOWN: DwCode = DwCode::new("DW0173", ExitTier::Build, Kind::Validity);
    }
    crate::dw_code! {
        /// (i18n) An l10n sidecar does not correctly cover a declared language: the
        /// `l10n/<code>.json` file is absent, its envelope (`campaign_id` / `lang` /
        /// `dsl_version`) is inconsistent, or it is **missing** a key from the
        /// authoritative inventory (under-coverage). English (`en`) is implicit and
        /// never declared, so it is never checked.
        pub const L10N_MISSING: DwCode = DwCode::new("DW0180", ExitTier::Build, Kind::Validity);
    }
    crate::dw_code! {
        /// (i18n) An l10n sidecar carries an **orphan** key that is not in the
        /// authoritative string inventory derived from the stage docs (over-coverage).
        pub const L10N_ORPHAN: DwCode = DwCode::new("DW0181", ExitTier::Build, Kind::Validity);
    }
    crate::dw_code! {
        /// (i18n / harness oracle) A player-visible string — authored English or any
        /// sidecar translation — contains the reserved completion-marker sigil
        /// `[dw:complete`. That chat sequence is the validation bot's per-objective
        /// completion oracle; content carrying it could forge a passing critical-path
        /// step. The channel is reserved, not merely conventional.
        pub const MARKER_RESERVED: DwCode = DwCode::new("DW0182", ExitTier::Build, Kind::Validity);
    }
    crate::dw_code! {
        /// (i18n v2) A player-visible string — authored English or any sidecar
        /// translation — contains a character from the reserved private-use block the
        /// compiler uses to carry an l10n key from the stage docs to the text
        /// component it is emitted into ([`crate::l10n::TR_SIGIL`]). Content carrying
        /// it could impersonate a translation tag, or survive into the datapack and
        /// render as a tofu box. The block is reserved, not merely conventional.
        pub const TR_SIGIL_RESERVED: DwCode = DwCode::new("DW0183", ExitTier::Build, Kind::Validity);
    }
    crate::dw_code! {
        /// (i18n v2) A declared language has no entry in the Minecraft language-code
        /// mapping table ([`crate::l10n::mc_lang_code`]), so the resource pack has no
        /// filename to write its `assets/delvewright/lang/<code>.json` under. A
        /// language is never silently dropped: either the code is corrected to a
        /// mapped one, or the table gains the entry.
        pub const LANG_CODE_UNMAPPED: DwCode = DwCode::new("DW0184", ExitTier::Build, Kind::Validity);
    }
    crate::dw_code! {
        /// (i18n v2) A campaign l10n sidecar defines a key in the reserved
        /// `delvewright.` **chrome** namespace ([`crate::chrome`]). Those are the
        /// engine's own on-screen strings — `New objective: `, `Choose your class`,
        /// the default a bonfire shows — owned by the compiler, translated with it,
        /// and authored by no campaign; a sidecar row under that prefix would be
        /// written into the language file and silently replace product chrome for that
        /// language. The namespace is reserved, not merely conventional.
        pub const CHROME_RESERVED: DwCode = DwCode::new("DW0186", ExitTier::Build, Kind::Validity);
    }
    crate::dw_code! {
        /// (i18n v2) An l10n sidecar row was translated from English the campaign no
        /// longer holds: its `source` entry differs from the key's canonical English.
        /// The translation is present, applied and **wrong**, and no key-set check can
        /// see it — `DW0180`/`DW0181` compare key SETS, and a rewritten line moves no
        /// key. Load-bearing for entity display names, whose key belongs to the first
        /// site declaring a given text, so renaming one body can migrate a key to
        /// another body and the row that goes stale is not the one the author edited.
        pub const L10N_STALE: DwCode = DwCode::new("DW0187", ExitTier::Build, Kind::Claim(Claim::Declared));
    }
    crate::dw_code! {
        /// (i18n v2) An l10n sidecar records provenance for only some of its rows (or
        /// none), so `DW0187` cannot see the rest. A warning, not an error: the
        /// `source` map is additive, and this is the one-version deprecation window
        /// before it is required. It states the unguarded row count, so an
        /// unadopted sidecar is a reported number on every run rather than silence
        /// that reads like a pass.
        pub const L10N_PROVENANCE_MISSING: DwCode = DwCode::new("DW0188", ExitTier::Build, Kind::Report(Intent::TranslationsTraced));
    }
    crate::dw_code! {
        /// (v0.4, widened by spec-0084, narrowed by spec-0097) An image id a campaign
        /// declares is malformed (not a bare kebab token) — a body's `skin.texture_id`
        /// or a `world.textures[]` row's `id` — or a `world.textures[]` row's `id` is
        /// duplicated. A skin's `texture_id` names a file two bodies may both wear. A missing `model` is a
        /// schema error (`DW0100`); a missing PNG is a build error (`DW0309`).
        pub const SKIN_INVALID: DwCode = DwCode::new("DW0190", ExitTier::Build, Kind::Validity);
    }
    crate::dw_code! {
        /// (v0.4) A wave mob `effects[].effect` is not a known 1.21.11 effect id.
        pub const EFFECT_UNKNOWN: DwCode = DwCode::new("DW0192", ExitTier::Build, Kind::Validity);
    }
    crate::dw_code! {
        /// (v0.4) A `set-block` / `interact.prop` block id is not a known 1.21.11
        /// block id.
        pub const BLOCK_UNKNOWN: DwCode = DwCode::new("DW0193", ExitTier::Build, Kind::Validity);
    }
    crate::dw_code! {
        /// (v0.5) An area `lighting.min_light` is out of the 1..=14 range (spec-0010).
        pub const LIGHTING_RANGE: DwCode = DwCode::new("DW0196", ExitTier::Build, Kind::Validity);
    }

    crate::dw_code! {
        /// (spec-0091) **A view aimed past the served view distance.** What a
        /// body is farther from than the served radius is never sent to its
        /// client, so a far view is a declaration (`world.view_distance`), and a
        /// thing aimed past it cannot render. Four shapes of one rule: a declared
        /// `view_distance` outside `FLOOR..=CEILING` (validation tier, exit 1,
        /// on `/content/view_distance`); a site-plan sightline or view longer
        /// than the served radius (validation tier, `crate::viewdistance`); and
        /// a cutscene keyframe farther from its aim than it (build tier, exit 3,
        /// against the assembled world). A showcase camera is not judged: its
        /// picture is not a player's view, and its frame draws to its own
        /// distance. Prescription, in every shape:
        /// the fewest chunks that serve the distance, or the two ends nearer.
        pub const VIEW_BEYOND_SERVED: DwCode = DwCode::new("DW0956", ExitTier::Build, Kind::Validity);
    }

    // -- DSL v0.10 runtime state (spec-0031) ---------------------------------

    crate::dw_code! {
        /// (v0.10, spec-0031) A `state/<kebab>` reference — in a `requires_state`
        /// comparison or in a `set-state`/`add-state`/`clear-state` verb — names a
        /// datum the campaign never declares in the stage-5 `state` list. Unlike a
        /// flag, a datum IS declared: its scope and its initial value are facts no
        /// use site can supply, so an undeclared reference is not "a datum that
        /// happens to start at zero", it is a datum with no defined multiplayer
        /// semantics at all. Validation-tier (exit 1). Prescription: declare it, or
        /// fix the id.
        pub const STATE_UNDECLARED: DwCode = DwCode::new("DW0500", ExitTier::Build, Kind::Validity);
    }

    crate::dw_code! {
        /// An asset's licence is outside the ADR-0013 allowlist, or its record lacks
        /// a field the allowlist's rule for that asset requires. One code for every
        /// asset that records a licence: a prefab catalog card (`delvec prefab`,
        /// `delvec::admit::diag::DW_LICENSE`) and an image a campaign declares in
        /// `world.textures[]` (spec-0084 §6.3, `crate::license`).
        pub const LICENSE_REFUSED: DwCode = DwCode::new("DW0741", ExitTier::Build, Kind::Validity);
    }
    crate::dw_code! {
        /// (spec-0084 §6.2) A `world.textures[]` row's file is not an image the
        /// named texture can be replaced by: not a PNG, not `k·w₀ × k·h₀` of the
        /// vanilla frame (or `k·w₀ × n·k·h₀` with a sidecar), a sidecar that does not
        /// parse as vanilla's animation metadata, or bytes identical to vanilla's.
        pub const TEXTURE_IMAGE: DwCode = DwCode::new("DW0940", ExitTier::Build, Kind::Validity);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tier's arithmetic is the CLI's published contract
    /// (`docs/reference/compiler.md` §1), so it is asserted rather than left to
    /// whoever next reads the `match`.
    #[test]
    fn a_tier_maps_to_its_published_exit_status() {
        assert_eq!(ExitTier::Analysis.exit_status(), 2);
        assert_eq!(ExitTier::Build.exit_status(), 3);
    }

    /// A code carries the tier it was declared with, independently of what its
    /// number happens to spell — which is the
    /// whole point of moving the tier off the code's spelling. `DW0312` is the
    /// live instance: a `DW03xx` number that exits 2.
    #[test]
    fn a_code_carries_the_tier_it_declares_not_the_one_its_number_spells() {
        // `let`, not `const`: a `const NAME: DwCode = …` here would be a SECOND
        // diagnostic constant declaring a live code, and `tools/ci/check-dw-codes.py`
        // reads every `crates/**/*.rs` — it refuses one code declared twice, and
        // it is right to. Measured: this test written with `const` reds that gate
        // on all three codes.
        let analysis_spelt_dw03 = DwCode::new("DW0312", ExitTier::Analysis, Kind::Validity);
        let build_spelt_dw03 = DwCode::new("DW0311", ExitTier::Build, Kind::Validity);

        assert_eq!(analysis_spelt_dw03.exit_tier(), ExitTier::Analysis);
        assert_eq!(analysis_spelt_dw03.exit_tier().exit_status(), 2);
        assert_eq!(build_spelt_dw03.exit_tier().exit_status(), 3);
    }

    /// A code carries the kind it was declared with, and the kind alone says
    /// whether it refuses.
    #[test]
    fn a_code_carries_its_kind_and_the_kind_decides_its_outcome() {
        let validity = DwCode::new("DW0100", ExitTier::Build, Kind::Validity);
        let claim = DwCode::new("DW0203", ExitTier::Build, Kind::Claim(Claim::Attainable));
        let report = DwCode::new("DW0822", ExitTier::Build, Kind::Report(Intent::None));
        assert_eq!(validity.kind(), Kind::Validity);
        assert_eq!(claim.kind().claim(), Some(Claim::Attainable));
        assert_eq!(report.kind().intent(), Some(Intent::None));
        assert!(validity.kind().refuses() && claim.kind().refuses());
        assert!(!report.kind().refuses());
        assert_eq!(report.exit_tier(), ExitTier::Build);
    }

    /// The vocabulary of intents is a closed set of distinct kebab-case names,
    /// each with a family and a phrase: `ALL` is every variant but `None`.
    #[test]
    fn the_vocabulary_of_intents_is_closed_and_each_names_one_property() {
        let mut names: Vec<&str> = Intent::ALL.iter().map(|i| i.name()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), Intent::ALL.len(), "two intents share a name");
        for i in Intent::ALL {
            assert!(
                i.name().chars().all(|c| c.is_ascii_lowercase() || c == '-'),
                "{}",
                i.name()
            );
            assert!(!i.family().is_empty() && !i.property().is_empty());
        }
        assert_eq!(Intent::None.name(), "none");
        assert!(Intent::PlayInLight.handed_by_default());
        assert!(!Intent::ShotsRead.handed_by_default());
    }
}
