//! **The craft report** (spec-0151 §9): what a proven build found that no
//! document declared, and what each intent of the vocabulary judged.
//!
//! A finding's outcome is its code's kind's ([`delvewright_dsl::Kind`]): a
//! finding under a `Report` code whose intent the campaign does not declare
//! refuses nothing, and is a row here. Every proven build writes
//! `validation/craft-report.json`, zero rows included, and prints its
//! `checks:` line.

use std::collections::BTreeMap;

use delvewright_dsl::{Diagnostic, DwCode, Intent, Intents};
use serde_json::{Value, json};

/// The path of the report in the proving tree.
pub const PATH: &str = "validation/craft-report.json";

/// The format mark of [`PATH`].
pub const FORMAT: u32 = 1;

/// **What a build's phases reported, and how many objects each report code's
/// checks judged.** Rows are kept in the order they were raised: validation,
/// analysis, then the bench.
#[derive(Debug, Default, Clone)]
pub struct Craft {
    reports: Vec<Diagnostic>,
    judged: BTreeMap<&'static str, usize>,
}

impl Craft {
    /// Nothing reported, nothing judged.
    pub fn new() -> Self {
        Craft::default()
    }

    /// Keep the findings of `ds` that report. A finding that refuses is not a
    /// row: it stopped the run where it was raised.
    pub fn report(&mut self, ds: impl IntoIterator<Item = Diagnostic>) {
        self.reports.extend(ds.into_iter().filter(|d| !d.refuses()));
    }

    /// Record that the checks of `code` judged `n` more objects.
    pub fn judged(&mut self, code: DwCode, n: usize) {
        *self.judged.entry(code.id()).or_insert(0) += n;
    }

    /// Join another phase's rows and counts after these.
    pub fn extend(&mut self, other: Craft) {
        self.reports.extend(other.reports);
        for (c, n) in other.judged {
            *self.judged.entry(c).or_insert(0) += n;
        }
    }

    /// The rows, in order.
    pub fn reports(&self) -> &[Diagnostic] {
        &self.reports
    }

    /// The codes of the registry that report under `intent`, in code order.
    pub fn codes_of(intent: Intent) -> Vec<&'static str> {
        delvewright_dsl::diagnostic::declared()
            .into_iter()
            .filter(|d| d.kind.intent() == Some(intent))
            .map(|d| d.code)
            .collect()
    }

    /// How many objects the checks of `intent`'s codes judged: the sum over
    /// the codes whose checks stated a count, and the codes that stated none.
    pub fn judged_under(&self, intent: Intent) -> (usize, Vec<&'static str>) {
        let mut n = 0;
        let mut unstated = Vec::new();
        for c in Craft::codes_of(intent) {
            match self.judged.get(c) {
                Some(k) => n += k,
                None => unstated.push(c),
            }
        }
        (n, unstated)
    }

    /// The report as JSON: every member of the vocabulary with whether the
    /// campaign declares it, its codes and the objects its checks judged; then
    /// every row, in order.
    pub fn to_json(&self, intents: &Intents) -> Value {
        let members: Vec<Value> = Intent::ALL
            .iter()
            .map(|i| {
                let (n, unstated) = self.judged_under(*i);
                json!({
                    "intent": i.name(),
                    "property": i.property(),
                    "declared": intents.declares(*i),
                    "codes": Craft::codes_of(*i),
                    "judged": n,
                    "codes_stating_no_count": unstated,
                    "reports": self.reports.iter().filter(|d| d.kind().intent() == Some(*i)).count(),
                })
            })
            .collect();
        let rows: Vec<Value> = self
            .reports
            .iter()
            .map(|d| {
                json!({
                    "code": d.code,
                    "intent": d.kind().intent().map_or("none", Intent::name),
                    "at": at(d),
                    "message": d.message,
                })
            })
            .collect();
        json!({
            "format": FORMAT,
            "intents": members,
            "reports": rows,
        })
    }

    /// The line a proven build prints after its last check (spec-0151 §9).
    /// `registered` is the bench's registry: every check the engine has, the
    /// document checks `delvec validate` runs among them, whether or not this
    /// campaign reached it. What this build ran and kept is the `proofs:`
    /// line's.
    pub fn checks_line(&self, registered: usize) -> String {
        let codes: std::collections::BTreeSet<&str> =
            self.reports.iter().map(|d| d.code.as_str()).collect();
        let mut by: BTreeMap<&'static str, usize> = BTreeMap::new();
        for d in &self.reports {
            *by.entry(d.kind().intent().map_or("none", Intent::name))
                .or_insert(0) += 1;
        }
        let by_intent = if by.is_empty() {
            "none".to_string()
        } else {
            by.iter()
                .map(|(i, n)| format!("{i} {n}"))
                .collect::<Vec<_>>()
                .join(", ")
        };
        format!(
            "checks: {registered} registered on the bench — refused 0; {} report(s) under {} \
             code(s), by intent: {by_intent}; → {PATH}",
            self.reports.len(),
            codes.len(),
        )
    }

    /// The lines that state, for each declared intent, what its checks judged
    /// — a zero included (spec-0151 §8).
    pub fn declared_lines(&self, intents: &Intents) -> Vec<String> {
        intents
            .iter()
            .map(|i| {
                let (n, unstated) = self.judged_under(i);
                let tail = if unstated.is_empty() {
                    String::new()
                } else {
                    format!(
                        "; {} code(s) state no count: {}",
                        unstated.len(),
                        unstated.join(" ")
                    )
                };
                format!("intent {}: declared — {n} object(s) judged{tail}", i.name())
            })
            .collect()
    }
}

/// Where a row is: the stage and the path, as a refusal prints them.
fn at(d: &Diagnostic) -> String {
    match (d.stage.is_empty(), d.path.is_empty()) {
        (true, true) => String::new(),
        (false, true) => d.stage.clone(),
        (true, false) => d.path.clone(),
        (false, false) => format!("{} {}", d.stage, d.path),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refusing_finding_is_not_a_row_and_a_report_is() {
        let mut c = Craft::new();
        let report = Diagnostic::new(
            crate::compiler::light::DW_DARK_UNMITIGATED,
            "build",
            "",
            "dark",
        );
        let refusal = Diagnostic::new(delvewright_dsl::codes::SCHEMA, "world", "/x", "bad");
        c.report([report.clone(), refusal]);
        assert_eq!(c.reports(), &[report]);
        let j = c.to_json(&Intents::none());
        assert_eq!(j["reports"].as_array().unwrap().len(), 1);
        assert_eq!(j["reports"][0]["intent"], "play-in-light");
        assert_eq!(
            j["intents"].as_array().unwrap().len(),
            Intent::ALL.len(),
            "every member of the vocabulary is listed"
        );
        assert!(
            c.checks_line(3)
                .contains("1 report(s) under 1 code(s), by intent: play-in-light 1")
        );
    }

    #[test]
    fn a_declared_intent_that_judges_nothing_says_zero() {
        let mut c = Craft::new();
        c.judged(crate::compiler::light::DW_DARK_UNMITIGATED, 0);
        let lines = c.declared_lines(&Intents::of(&[Intent::PlayInLight]));
        assert_eq!(lines.len(), 1);
        assert!(
            lines[0].contains("play-in-light: declared — 0 object(s) judged"),
            "{}",
            lines[0]
        );
    }
}
