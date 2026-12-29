// packager/glk_answer_block.rs — the composed answer, its verdict, citations and
// signals.

use super::{GLKConfidenceSignals, PackagerConfidenceLevel};

/// The composed answer ready for the ARIA presentation layer.
#[derive(Debug, Clone, PartialEq)]
pub struct GLKAnswerBlock {
    /// The composed answer text. Source: GroundedSynthesis output injected by the
    /// AriaMcpKit layer; GLKResultsPackager never calls GroundedSynthesis directly.
    pub answer: String,
    /// The gate verdict (`Confident` or `Intermediate`; WEAK carries no
    /// block). The ARIA boundary renders `confidence:` from this value.
    pub confidence_level: PackagerConfidenceLevel,
    /// Drawer IDs of the top citations that back the answer: the first
    /// five hydrated hits, in rank order.
    pub citation_ids: Vec<String>,
    /// The four computed gate signals.
    pub signals: GLKConfidenceSignals,
}
