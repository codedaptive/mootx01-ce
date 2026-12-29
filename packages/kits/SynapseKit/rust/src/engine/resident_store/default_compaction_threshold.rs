//! `DEFAULT_COMPACTION_THRESHOLD`: the tombstone ratio that triggers compaction.

/// Tombstone compaction threshold: when (dead / total) > threshold,
/// compact is called automatically after the next write.
pub const DEFAULT_COMPACTION_THRESHOLD: f64 = 0.25;
