//! ReplicationCursor: the watermark and counts a replication run returns.

use substrate_types::hlc::HLC;

// MARK: - ReplicationCursor

/// Watermark returned from `replicate()`. Records the maximum HLC
/// observed across all copied rows and audit events.
#[derive(Debug, Clone, PartialEq)]
pub struct ReplicationCursor {
    /// Highest HLC observed. `None` when source was empty.
    pub hlc_watermark: Option<HLC>,
    /// Total rows written across all tables.
    pub rows_written: usize,
    /// Total audit events copied.
    pub audit_events_written: usize,
    /// Number of blobs written during this run.
    /// Full-snapshot: count of blobs copied from source.
    /// Incremental: count of blob put/delete operations applied.
    /// Zero for an empty source or a run that touched no blobs.
    pub blobs_written: usize,
}
