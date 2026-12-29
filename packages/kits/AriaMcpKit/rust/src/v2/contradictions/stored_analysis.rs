use super::v2_contradiction_analysis_binding::V2ContradictionAnalysisBinding;
use super::v2_contradiction_candidate::V2ContradictionCandidate;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct StoredAnalysis {
    pub(super) binding: V2ContradictionAnalysisBinding,
    pub(super) created_at_ms: i64,
    pub(super) expires_at_ms: i64,
    pub(super) last_accessed_at_ms: i64,
    pub(super) candidates: Vec<V2ContradictionCandidate>,
    pub(super) retained_bytes: usize,
}
