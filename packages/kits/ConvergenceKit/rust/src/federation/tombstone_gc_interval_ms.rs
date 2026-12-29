/// How often (ms) the federation pull triggers a tombstone GC sweep. 24 h.
///
/// GC pressure is tiny — tombstones accumulate at the delete rate, not the
/// overall write rate. A daily sweep is far more frequent than needed to keep
/// tombstone count bounded; the retention window is 90 d (90× the interval).
pub const TOMBSTONE_GC_INTERVAL_MS: i64 = 86_400_000; // 24 h
