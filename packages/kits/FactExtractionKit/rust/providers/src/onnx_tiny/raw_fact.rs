use fact_extraction_kit::{FactAssertionKind, FactCandidate};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct RawFact {
    subject: Option<String>,
    predicate: Option<String>,
    object: Option<String>,
    #[serde(rename = "evidence")]
    evidence_quote: Option<String>,
}

impl RawFact {
    pub(super) fn is_explicit_empty(&self) -> bool {
        [&self.subject, &self.predicate, &self.object, &self.evidence_quote]
            .iter().all(|value| value.as_deref() == Some(""))
    }
    pub(super) fn into_candidate(self, source_text: &str) -> FactCandidate {
        let subject = self.subject.unwrap_or_default();
        let object = self.object.unwrap_or_default();
        let evidence_quote = self
            .evidence_quote
            .filter(|value| !value.is_empty() && source_text.contains(value))
            .or_else(|| {
                source_text
                    .lines()
                    .find(|line| {
                        line.to_lowercase().contains(&subject.to_lowercase())
                            && line.to_lowercase().contains(&object.to_lowercase())
                    })
                    .map(str::to_owned)
            })
            .unwrap_or_default();
        FactCandidate {
            subject,
            predicate: self.predicate.unwrap_or_default(),
            object,
            evidence_quote,
            confidence: 0.8,
            assertion_kind: FactAssertionKind::Asserted,
            search_aliases: Vec::new(),
            source_attribution_proof:None,
        }
    }
}

#[cfg(test)]
#[path = "raw_fact_tests.rs"]
mod tests;
