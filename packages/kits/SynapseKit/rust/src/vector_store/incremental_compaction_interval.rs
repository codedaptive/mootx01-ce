//! `INCREMENTAL_COMPACTION_INTERVAL`: how often a clean snapshot is materialized.

/// Periodically materialize a clean snapshot to bound accumulated tombstones.
pub(super) const INCREMENTAL_COMPACTION_INTERVAL: usize = 1_024;
