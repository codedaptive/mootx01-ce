//! `AttributedEvidenceBlock::new`.

use super::attributed_evidence_block::AttributedEvidenceBlock;
use super::evidence_span::EvidenceSpan;

impl AttributedEvidenceBlock {
    pub fn new(source_id: &str, source_revision: &str, text: &str, attribution: &str,
        protected_spans: Vec<EvidenceSpan>) -> Self {
        Self { source_id: source_id.into(), source_revision: source_revision.into(),
            text: text.into(), original_spans: Vec::new(), attribution: attribution.into(),
            protected_spans }
    }
}
