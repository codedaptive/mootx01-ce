// temporal_causality_fold/fold_result.rs
//
// `FoldResult`: Result of a fold pass.

use std::collections::HashMap;

use substrate_types::HLC;

use super::TemporalCausalityKey;

/// Result of a fold pass.
pub struct FoldResult {
    /// Aggregated per-key deltas in stable insertion order.
    pub deltas: Vec<(TemporalCausalityKey, i64)>,
    /// HLC of the last new entry processed, or start_watermark if none.
    pub new_watermark: HLC,
    /// DECAYED per-key weights (§6.8): each pair occurrence
    /// contributes exp(−age·ln2/τ), age measured from the pair's NEWER
    /// entry to the decay clock. Empty unless `fold_with_decay` was used.
    pub weighted_deltas: HashMap<TemporalCausalityKey, f64>,
}
