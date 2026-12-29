//! `EvidenceSpan`: a span in Unicode scalars and UTF-8 bytes.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvidenceSpan {
    pub start_scalar: usize, pub end_scalar: usize,
    pub start_utf8_byte: usize, pub end_utf8_byte: usize,
}
