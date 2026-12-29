use super::{FactAssertionKind, FactSourceSpan};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroundedFactCandidate {
    #[serde(default,skip_serializing_if="Option::is_none")]
    pub source_attribution_proof: Option<crate::SourceAttributionProof>,
    pub subject: String,
    pub predicate: String,
    pub object: String,
    pub evidence_quote: String,
    pub evidence_span: FactSourceSpan,
    pub confidence: f64,
    pub assertion_kind: FactAssertionKind,
    pub search_aliases: Vec<String>,
    pub search_projection: String,
}
