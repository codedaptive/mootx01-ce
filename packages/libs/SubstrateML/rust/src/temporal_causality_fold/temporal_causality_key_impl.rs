// temporal_causality_fold/temporal_causality_key_impl.rs
//
// Inherent impl of `TemporalCausalityKey`.

use super::{TemporalCausalityKey, TemporalFieldCoord};

impl TemporalCausalityKey {
    pub fn new(source: TemporalFieldCoord, target: TemporalFieldCoord, lag_bucket: i32) -> Self {
        TemporalCausalityKey { source, target, lag_bucket }
    }
}
