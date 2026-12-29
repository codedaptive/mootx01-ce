// StrictTranscriptEvidence: the evidence carried only for the transcript operation.

/// Evidence carried only for the transcript operation.  Generic rerank
/// reports keep their compact shape and best-effort semantics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StrictTranscriptEvidence {
    pub available: bool,
    pub reason: Option<String>,
    pub active_model_id: Option<String>,
    pub active_model_version: Option<String>,
    pub query_dimension: Option<usize>,
    pub fresh_head_candidates: usize,
    pub scored_head_candidates: usize,
    /// Classifier receipt, deliberately distinct from the active Arctic
    /// encoder row above.
    pub classifier_profile_id: Option<String>,
    pub classifier_model_revision: Option<String>,
    /// Fixed recipe values captured after strict validation, not supplied by
    /// an ARIA projection default.
    pub validated_pool_limit: Option<usize>,
    pub validated_head_limit: Option<usize>,
    pub validated_spans_limit: Option<usize>,
    pub validated_rrf_k: Option<usize>,
    /// Serving-generation receipt from the strict Synapse snapshot.
    pub serving_generation: Option<i64>,
    /// Every scored-head member was validated against its FNV content version.
    pub freshness_verified: bool,
}

impl StrictTranscriptEvidence {
    pub fn unavailable(reason: &str) -> Self {
        Self {
            available: false,
            reason: Some(reason.to_string()),
            active_model_id: None,
            active_model_version: None,
            query_dimension: None,
            fresh_head_candidates: 0,
            scored_head_candidates: 0,
            classifier_profile_id: None,
            classifier_model_revision: None,
            validated_pool_limit: None,
            validated_head_limit: None,
            validated_spans_limit: None,
            validated_rrf_k: None,
            serving_generation: None,
            freshness_verified: false,
        }
    }
}
