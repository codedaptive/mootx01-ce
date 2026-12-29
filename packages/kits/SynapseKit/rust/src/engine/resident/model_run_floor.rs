//! `MODEL_RUN_FLOOR`: a run-count limit behind `ResidentVectorArray::is_fragmented`.

/// Runs an array may carry before `is_fragmented` can say yes. A handful of
/// runs costs a scan nothing, and a small array is cheap to leave alone, so the
/// floor keeps tiny and few-model arrays from compacting at all.
pub const MODEL_RUN_FLOOR: usize = 64;
