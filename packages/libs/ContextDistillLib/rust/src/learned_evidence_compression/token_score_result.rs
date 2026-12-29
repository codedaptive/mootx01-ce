//! `TokenScoreResult`: a token scorer's answer for one block.

use super::evidence_span::EvidenceSpan;
use super::token_keep_score::TokenKeepScore;

#[derive(Clone, Debug)]
pub struct TokenScoreResult {
    pub package_id: String, pub tokenizer_id: String, pub recipe_id: String,
    pub covered_spans: Vec<EvidenceSpan>, pub scores: Vec<TokenKeepScore>, pub truncated: bool,
}
