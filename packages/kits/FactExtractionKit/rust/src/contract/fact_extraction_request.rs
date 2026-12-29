use super::FactSourceSpan;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FactExtractionRequest {
    pub source_id: String,
    pub source_digest: String,
    pub source_text: String,
    pub eligible_source_spans: Vec<FactSourceSpan>,
    pub maximum_facts: usize,
}
