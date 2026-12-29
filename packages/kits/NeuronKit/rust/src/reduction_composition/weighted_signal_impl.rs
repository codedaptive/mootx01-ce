// reduction_composition/weighted_signal_impl.rs
//
// Inherent impl of `WeightedSignal`.

use crate::reduction_signals::ReductionSignal;

use super::WeightedSignal;

impl WeightedSignal {
    /// Build a weighted term with the default weight of 1.0.
    pub fn new(signal: ReductionSignal) -> Self {
        WeightedSignal { signal, weight: 1.0 }
    }

    /// Build a weighted term with an explicit weight.
    pub fn weighted(signal: ReductionSignal, weight: f64) -> Self {
        WeightedSignal { signal, weight }
    }
}
