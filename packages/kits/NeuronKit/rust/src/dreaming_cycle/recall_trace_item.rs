// dreaming_cycle/recall_trace_item.rs
//
// The `RecallTraceItem` struct.

/// Minimal identity-free projection of a recall-trace row — the only two
/// fields the cycle reads (the reward source maps `used` to a reward).
#[derive(Clone, Debug, PartialEq)]
pub struct RecallTraceItem {
    pub target: String,
    pub used: bool,
}
