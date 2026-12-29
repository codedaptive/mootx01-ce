//! `LLMLinguaWordScore`: one scored LLMLingua word.

use super::evidence_span::EvidenceSpan;

#[derive(Clone, Debug)]
pub struct LLMLinguaWordScore {
    pub span: EvidenceSpan, pub text: String, pub keep_score: f64,
    pub chunk_index: usize, pub budget_token_count: usize,
}
