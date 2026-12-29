use super::FactQualificationScore;
use crate::FactSourceSpan;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FactQualificationResult {
    pub input_identity: String,
    pub package_id: String,
    pub provider_recipe_id: String,
    pub catalog_id: String,
    pub catalog_version: u32,
    pub catalog_digest: String,
    pub scores: Vec<FactQualificationScore>,
    pub covered_spans: Vec<FactSourceSpan>,
    pub truncated: bool,
}
