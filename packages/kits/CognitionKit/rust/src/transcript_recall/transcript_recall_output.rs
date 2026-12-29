//! The transcript recipe's output type.

use genius_locus_kit::cross_encoder_stage::{CrossEncoderReport, StrictTranscriptEvidence};

use crate::precise_recall::PreciseMatch;

#[derive(Debug, Clone, PartialEq)]
pub struct TranscriptRecallOutput {
    pub matches: Vec<PreciseMatch>,
    pub cross_encoder: CrossEncoderReport,
    pub strict: StrictTranscriptEvidence,
}
