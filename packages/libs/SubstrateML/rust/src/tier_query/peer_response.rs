// tier_query/peer_response.rs
//
// `PeerResponse`.

use substrate_types::RecallResult;

#[derive(Debug, Clone)]
pub struct PeerResponse {
    pub peer_estate: [u8; 16],
    /// Contribution from this peer. Uses the canonical RecallResult from
    /// substrate-types, which carries rows (Vec<RecallScore>), a
    /// DistanceBreakdown, an optional confidence interval, and a
    /// primitive_name.
    pub contribution: RecallResult,
    pub consumed_epsilon: f64,
    pub consumed_delta: f64,
}
