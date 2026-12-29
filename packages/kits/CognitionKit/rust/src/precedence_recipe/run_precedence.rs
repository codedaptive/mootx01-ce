use neuron_kit::precedence;
use substrate_ml::temporal_causality_fold::{
    TemporalAuditEntry, TemporalCausalityFold, TemporalFieldCoord,
};
use substrate_types::hlc::HLC;

use super::PrecedenceOutput;

/// Fold `entries` into T-matrix deltas and rank the antecedents most
/// predictive of `target`, returning the top `k`.
///
/// `window_minutes` sets the lag-bucket resolution. `HLC::ZERO` is the
/// cold-start watermark: every entry is treated as new.
///
/// Empty `entries`, `k == 0`, or no pair targeting `target` yields an
/// empty antecedent list (B-8).
pub fn run_precedence(
    entries: &[TemporalAuditEntry],
    target: &TemporalFieldCoord,
    k: usize,
    window_minutes: i32,
) -> PrecedenceOutput {
    let entry_count = entries.len();
    let fold_result = TemporalCausalityFold::fold(entries, window_minutes, HLC::ZERO);
    let antecedents = precedence(&fold_result.deltas, target, k);
    PrecedenceOutput { antecedents, entry_count }
}
