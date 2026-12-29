//! `V2TunnelDecision`: the decision of a `moot_review_tunnel` call.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum V2TunnelDecision { Accept, Endorse, Reject }
