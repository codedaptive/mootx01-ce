use serde::Serialize;

use super::V2DreamedTunnelPair;

/// The completed `data` object. Its encoded keys are the fixture's public
/// camel-case contract; lifecycle status belongs to the surrounding envelope.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct V2DreamCycleReceipt {
    pub candidates_considered: u64,
    /// Always empty for the v2 dream, whose REM-ALPHA cycle files no
    /// proposals; kept so the field's required status holds.
    pub proposals_emitted: Vec<String>,
    /// Pairs REM-ALPHA sent to the dream sink, in report order.
    pub dreamed_tunnel_pairs: Vec<V2DreamedTunnelPair>,
    pub suppressed_duplicates: u64,
    pub below_threshold: u64,
    pub contradictions_proposed: u64,
    pub contradiction_candidates_borderline: u64,
    /// Absent rather than null when the step did not run. The declared dream
    /// data schema types these three as nonnegative integers and leaves them
    /// out of `required`, so a null would violate the contract while an absent
    /// key conforms. Skipping keeps the wire bytes identical in both ports.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subjects_backfilled: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub associations_written: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub associations_non_unique_probes: Option<u64>,
}
