// matrix/matrix/matrix_tier.rs — the F, C, O, T matrix tier and its default.
// Each impl block lives in the `matrix_tier/` folder beside this file.

use std::collections::HashMap;
use substrate_types::hlc::HLC;

use super::{MatrixCoOccurKey, MatrixFieldCell, MatrixTemporalKey};

mod add_signed;
mod apply;
mod counts;
mod decayed_co_occurrence;
mod decode_value_repr;
mod full_rebuild;
mod incremental_update;
mod rebuild;
mod rebuild_temporal;
mod rebuild_temporal_from_with_decay;

#[derive(Clone, Debug, PartialEq)]
pub struct MatrixTier {
    pub field_presence: HashMap<MatrixFieldCell, i64>,
    pub co_occurrence: HashMap<MatrixCoOccurKey, i64>,
    pub temporal_causality: HashMap<MatrixTemporalKey, i64>,
    pub live_row_count: i64,
    pub last_hlc: HLC,
    /// HLC of the last audit entry processed by `rebuild_temporal`.
    ///
    /// The hourly TemporalCausalitySignal uses this watermark to process only entries
    /// that arrived since the last T-population pass, avoiding redundant
    /// reprocessing of the full log. Initialized to `HLC::ZERO` (no pass
    /// has run yet) and advanced by every `rebuild_temporal` call.
    pub temporal_watermark_hlc: HLC,
    /// DECAYED O projection (§8.13): per-pair Σ exp(−age·ln2/τ_O)
    /// at `decayed_as_of_ms`, τ_O = §6.8 co-activation 60d, age from each
    /// bundle's capture HLC (the clock `rebuild` keys O on). FULL recompute
    /// every maintenance pass (exp-factor composition is not fp-associative,
    /// so an incremental merge cannot equal a recompute bit-for-bit). Arm
    /// surface only; counts stay the canonical scoring input. NOT persisted
    /// in the binary snapshot — the load path recomputes projections before
    /// any consumer reads them, so persisting would be dead bytes.
    pub co_occurrence_decayed: HashMap<MatrixCoOccurKey, f64>,
    /// DECAYED T projection (§8.13): fold-weighted pairs at τ_T = 30d, age
    /// from each pair's NEWER entry on the substituted event-time clock.
    pub temporal_causality_decayed: HashMap<MatrixTemporalKey, f64>,
    /// The decay clock (epoch ms) the projections were computed at; 0 =
    /// never computed (both maps empty).
    pub decayed_as_of_ms: i64,
}

impl Default for MatrixTier {
    fn default() -> Self {
        Self {
            field_presence: HashMap::new(),
            co_occurrence: HashMap::new(),
            temporal_causality: HashMap::new(),
            live_row_count: 0,
            last_hlc: HLC::ZERO,
            temporal_watermark_hlc: HLC::ZERO,
            co_occurrence_decayed: HashMap::new(),
            temporal_causality_decayed: HashMap::new(),
            decayed_as_of_ms: 0,
        }
    }
}
