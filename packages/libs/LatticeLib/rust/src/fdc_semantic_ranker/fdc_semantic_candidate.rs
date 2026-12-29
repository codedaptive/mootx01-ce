// fdc_semantic_ranker/fdc_semantic_candidate.rs — FdcSemanticCandidate, one ranked code.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FdcSemanticCandidate {
    pub code: String,
    pub score: i64,
    pub matched_features: usize,
}
