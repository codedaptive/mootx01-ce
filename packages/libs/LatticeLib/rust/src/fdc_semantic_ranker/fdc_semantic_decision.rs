// fdc_semantic_ranker/fdc_semantic_decision.rs — FdcSemanticDecision, the confidence-gated hierarchy answer.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FdcSemanticDecision {
    pub code: String,
    pub main_class: String,
    pub score: i64,
    pub runner_up_score: i64,
    pub matched_features: usize,
}
