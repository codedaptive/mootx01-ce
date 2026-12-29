//! `TokenKeepScore`: one token's keep score.

use super::evidence_span::EvidenceSpan;

#[derive(Clone, Debug)]
pub struct TokenKeepScore { pub token_index: usize, pub span: EvidenceSpan, pub keep_score: f64 }
