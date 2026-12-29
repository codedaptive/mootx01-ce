//! `AttributedEvidenceBlock`: one attributed source text and its spans.

use super::evidence_span::EvidenceSpan;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttributedEvidenceBlock {
    pub source_id: String, pub source_revision: String, pub text: String,
    pub original_spans: Vec<EvidenceSpan>, pub attribution: String,
    pub protected_spans: Vec<EvidenceSpan>,
}
