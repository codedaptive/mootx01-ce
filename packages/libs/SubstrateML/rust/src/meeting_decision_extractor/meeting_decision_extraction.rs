//! `MeetingDecisionExtraction`: One transcript's extraction outcome.

use super::{ExtractedDecision, RejectedDecisionLine};

/// One transcript's extraction outcome.
#[derive(Debug, Clone, PartialEq)]
pub struct MeetingDecisionExtraction {
    pub decisions: Vec<ExtractedDecision>,
    /// Lines that LOOKED like decision lines (matched a form prefix)
    /// but were rejected. Ordinary prose lines are not listed.
    pub rejected: Vec<RejectedDecisionLine>,
}
