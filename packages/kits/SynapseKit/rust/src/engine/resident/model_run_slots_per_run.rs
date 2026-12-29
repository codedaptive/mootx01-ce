//! `MODEL_RUN_SLOTS_PER_RUN`: a run-count limit behind `ResidentVectorArray::is_fragmented`.

/// Slots per run beyond which a large array counts as fragmented: the run
/// table is walked once per scan, so it is kept to about one entry per this
/// many slots. At 32 the walk is a few percent of the scan it precedes, and an
/// array compacts after about `count / 32` interleaved appends, so the
/// O(count) compaction costs a constant 32 slot-copies per append.
pub const MODEL_RUN_SLOTS_PER_RUN: usize = 32;
