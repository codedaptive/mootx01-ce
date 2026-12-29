// topology_analysis/topology_drawer_input.rs
//
// The `TopologyDrawerInput` struct.

// MARK: input descriptors

/// One drawer, reduced to the fields topology analysis reads. The caller
/// resolves store state (including the tombstone instant) before
/// constructing descriptors — this module never touches a store.
#[derive(Clone, Debug, PartialEq)]
pub struct TopologyDrawerInput {
    pub id: String,
    /// Lattice address; "" = unanchored sentinel.
    pub udc_code: String,
    /// Ingest clock, epoch milliseconds — the alive(t) playback boundary.
    pub filed_at: i64,
    /// Event time, epoch milliseconds — the recency signal.
    pub event_time: i64,
    /// True when the drawer is dead. Dead drawers are excluded from all
    /// math and appended with sentinel values.
    pub tombstoned: bool,
    /// The resolved tombstone instant; None when alive, and possibly None
    /// for a dead drawer whose instant could not be resolved (the node's
    /// `tombstoned_ts` is then None).
    pub tombstoned_at: Option<i64>,
    /// Sensitivity wire spelling (normal, elevated, restricted, secret);
    /// None leaves the node's `sensitivity` unset.
    pub sensitivity: Option<String>,
}
