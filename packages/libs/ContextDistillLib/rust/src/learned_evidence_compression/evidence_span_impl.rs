//! `EvidenceSpan::new`.

use super::evidence_span::EvidenceSpan;

impl EvidenceSpan {
    pub fn new(start_scalar: usize, end_scalar: usize,
        start_utf8_byte: usize, end_utf8_byte: usize) -> Self {
        Self { start_scalar, end_scalar, start_utf8_byte, end_utf8_byte }
    }
}
