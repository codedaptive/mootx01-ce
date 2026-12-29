//! `RejectedDecisionLine`: One rejected line with its reason (deviation-only reporting).

use super::DecisionRejectReason;

/// One rejected line with its reason (deviation-only reporting).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RejectedDecisionLine {
    pub line: usize,
    pub reason: DecisionRejectReason,
}
