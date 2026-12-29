use super::FactExtractorKind;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FactExtractorModelSpec {
    pub provider_id: String,
    pub model_id: String,
    pub model_version: String,
    pub schema_version: String,
    pub extractor_kind: FactExtractorKind,
    pub maximum_input_characters: usize,
    pub maximum_facts_per_source: usize,
}
