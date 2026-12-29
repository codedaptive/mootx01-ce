// temporal_causality_fold/temporal_causality_fold_impl.rs
//
// Inherent impl of `TemporalCausalityFold`.

use substrate_types::HLC;

use super::{DEFAULT_WINDOW_MINUTES, fold, FoldResult, lag_bucket, LAG_BUCKETS, TemporalAuditEntry, TemporalCausalityFold};

impl TemporalCausalityFold {
    pub const LAG_BUCKETS: [i32; 8] = LAG_BUCKETS;
    pub const DEFAULT_WINDOW_MINUTES: i32 = DEFAULT_WINDOW_MINUTES;

    pub fn lag_bucket(minutes: i32) -> i32 {
        lag_bucket(minutes)
    }

    pub fn fold(
        entries: &[TemporalAuditEntry],
        window_minutes: i32,
        start_watermark: HLC,
    ) -> FoldResult {
        fold(entries, window_minutes, start_watermark)
    }
}
