// temporal_causality_fold/fold.rs
//
// `fold`: Process a sorted entry sequence and return T-matrix deltas.

use substrate_types::HLC;

use super::{fold_with_decay, FoldResult, TemporalAuditEntry};

/// Process a sorted entry sequence and return T-matrix deltas.
///
/// Preconditions:
/// - entries is sorted ascending by HLC.
/// - Only entries with hlc > start_watermark are "new".
/// - Entries at or before the watermark within window_minutes serve as
///   sources for pair-matching.
pub fn fold(
    entries: &[TemporalAuditEntry],
    window_minutes: i32,
    start_watermark: HLC,
) -> FoldResult {
    fold_with_decay(entries, window_minutes, start_watermark, None, crate::decay::half_lives::TEMPORAL_CAUSALITY_SECONDS)
}
