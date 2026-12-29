//! `SynthesisData`, the typed intermediate of the grounded synthesis document.

use super::{CandidateRowData, ControlSignals};

/// Typed intermediate for the grounded synthesis document (§11.4).
pub struct SynthesisData {
    pub drawer_count: usize,
    /// Normalized extracted cue terms; None for whole-estate digest (no query: line).
    pub cue_terms: Option<Vec<String>>,
    /// Plain prose summary paragraph (no label).
    pub summary: String,
    /// Candidate section rows (rendered as S1 candidate block after summary).
    pub rows: Vec<CandidateRowData>,
    pub control: ControlSignals,
}
