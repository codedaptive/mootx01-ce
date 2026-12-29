//! `TokenScoreRequest`: one block sent to a token scorer.

use super::evidence_span::EvidenceSpan;

#[derive(Clone, Debug)]
pub struct TokenScoreRequest {
    pub block_id: String, pub text: String, pub protected_spans: Vec<EvidenceSpan>,
    pub deadline_millis: i64,
}
