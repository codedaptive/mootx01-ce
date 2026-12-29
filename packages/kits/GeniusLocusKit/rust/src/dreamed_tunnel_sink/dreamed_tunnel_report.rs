//! The dream sink's report: one outcome per candidate.

use super::DreamedTunnelOutcome;

/// One outcome per candidate, in input order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DreamedTunnelReport {
    /// The outcomes, one per candidate, in input order.
    pub outcomes: Vec<DreamedTunnelOutcome>,
}
