// fdc_semantic_ranker/fdc_semantic_metadata.rs — FdcSemanticMetadata, the ranker artifact's JSON metadata.

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct FdcSemanticMetadata {
    pub version: String,
    #[serde(rename = "feature_schema")]
    pub feature_schema: String,
    #[serde(rename = "feature_count")]
    pub feature_count: usize,
    #[serde(rename = "code_count")]
    pub code_count: usize,
    #[serde(rename = "entry_count")]
    pub entry_count: usize,
    pub codes: Vec<String>,
    pub norms: Vec<i64>,
    #[serde(rename = "model_sha256")]
    pub model_sha256: String,
}
