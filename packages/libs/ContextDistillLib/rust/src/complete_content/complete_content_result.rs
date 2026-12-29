//! `CompleteContentResult`: the complete-form output envelope.

use super::reference_expansion_error::ReferenceExpansionError;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CompleteContentResult {
    pub version: String,
    pub text: String,
    pub source_sha256: String,
    pub representation_sha256: String,
    pub visible_refs: bool,
    pub original_tokens: u64,
    pub output_tokens: u64,
    pub quality_qualified: bool,
    pub model_assistance: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference_expansion_error: Option<ReferenceExpansionError>,
}
