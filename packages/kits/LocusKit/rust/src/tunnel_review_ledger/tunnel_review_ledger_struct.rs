use super::TunnelReviewEntry;
use serde_json::Value;

/// Parsed form of the tunnel `ext` review ledger. See the module header for
/// contracts.
#[derive(Debug, Clone, Default)]
pub struct TunnelReviewLedger {
    /// Identity of the most recent lifecycle reviewer (accept/reject).
    pub reviewed_by: Option<String>,
    /// One entry per distinct endorser, kept sorted by `by` (byte order).
    pub endorsements: Vec<TunnelReviewEntry>,
    /// One entry per distinct model objector, kept sorted by `by`.
    pub objections: Vec<TunnelReviewEntry>,
    /// Unknown top-level `ext` keys, preserved verbatim on rewrite.
    pub(super) unknown: Vec<(String, Value)>,
}
