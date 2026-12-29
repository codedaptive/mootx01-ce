// autonomic_governor/topology_inputs_token.rs
//
// The `TopologyInputsToken` struct.

// ── Topology snapshot duty ────────────────────────────────────────────────────

/// A cheap, order-independent CHANGE-DETECTION token over the topology duty's
/// INPUTS, which skips recomputation when the estate is unchanged between
/// cadences. The token reduces to a STABLE `fingerprint` (process-independent)
/// that is persisted beside the snapshot and compared across restarts: the
/// duty's dirty-check compares the freshly-computed fingerprint against the one
/// loaded from disk, so an unchanged estate skips graph projection, encoding,
/// and rewriting on the first post-restart duty.
///
/// Built from already-fetched rows only — counts, maximum ingest/event
/// instants, dead counts, and a sorted digest of every topology-affecting
/// drawer, tunnel, active fact and wing/room/chest tree-node field. FNV-1a (not `DefaultHasher`) keeps the
/// digest identical across process runs so the fingerprint round-trips through disk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TopologyInputsToken {
    pub(super) drawer_count: usize,
    pub(super) tunnel_count: usize,
    pub(super) fact_count: usize,
    pub(super) dead_drawer_count: usize,
    pub(super) dead_tunnel_count: usize,
    pub(super) max_filed_at: Option<i64>,
    pub(super) max_event_time: Option<i64>,
    /// Stable FNV-1a over sorted, length-prefixed topology input records.
    pub(super) inputs_digest: u64,
}
