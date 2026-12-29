use super::support::invalid;
use fact_extraction_kit::{FactExtractionError, FactJudge, FactJudgeCandidate, FactJudgment, FactSourceAccess};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
struct Table {
    default_confidence: f64,
    entries: Vec<TableEntry>,
}
#[derive(Deserialize)]
struct TableEntry {
    template: String,
    fields: BTreeMap<String, String>,
    confidence: f64,
}

/// `stub-judge-v1`: a test-only judge that looks each candidate up in the
/// package's `stub_judge_table.json`, so the switch, the manifest and the
/// stage run end to end before a model judge exists.
///
/// Table: `{"default_confidence": c, "entries": [{"template": t, "fields":
/// {name: value}, "confidence": c}]}`. An entry is keyed by its template and
/// its non-empty fields as sorted `name=value` pairs, so a candidate's empty
/// fields never affect the lookup. A candidate with no entry gets
/// `default_confidence`. Confidences are not range-checked at load: one
/// outside [0, 1] fails the source at judge time as `InferenceFailed`, which
/// is how the shared vectors exercise that path.
pub struct StubFactJudge {
    default_confidence: f64,
    confidences: BTreeMap<String, f64>,
}

impl StubFactJudge {
    /// A stub over the table bytes. A table that does not decode, or two
    /// entries sharing a key, is `InvalidRequest`.
    pub fn new(table: &[u8]) -> Result<Self, FactExtractionError> {
        let table: Table = serde_json::from_slice(table).map_err(|_| invalid("stub judge table is invalid"))?;
        let mut confidences = BTreeMap::new();
        for entry in table.entries {
            if confidences.insert(Self::key(&entry.template, &entry.fields), entry.confidence).is_some() {
                return Err(invalid("stub judge table repeats an entry"));
            }
        }
        Ok(Self { default_confidence: table.default_confidence, confidences })
    }
    /// The lookup key: the template, then each non-empty field as
    /// `name=value` in name order, NUL-separated.
    fn key(template: &str, fields: &BTreeMap<String, String>) -> String {
        std::iter::once(template.to_owned())
            .chain(fields.iter().filter(|(_, v)| !v.is_empty()).map(|(k, v)| format!("{k}={v}")))
            .collect::<Vec<_>>()
            .join("\u{0}")
    }
}

impl StubFactJudge {
    /// The table's confidence for the candidate; the span text is unused.
    pub fn score(&self, candidate: &FactJudgeCandidate, _span_text: &str) -> Result<f64, FactExtractionError> {
        Ok(self
            .confidences
            .get(&Self::key(&candidate.template, &candidate.fields))
            .copied()
            .unwrap_or(self.default_confidence))
    }
}

impl FactJudge for StubFactJudge {
    /// The on-device verdict: `score`'s confidence. The source's access
    /// posture is not consulted, because nothing leaves the device.
    fn judge(&self, candidate: &FactJudgeCandidate, span_text: &str, _source: &FactSourceAccess)
        -> Result<FactJudgment, FactExtractionError> {
        Ok(FactJudgment::Local { confidence: self.score(candidate, span_text)? })
    }
}
