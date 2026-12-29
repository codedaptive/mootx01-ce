// reduction_composition/weighted_signal.rs
//
// The `WeightedSignal` struct.

use crate::reduction_signals::ReductionSignal;

/// One weighted term in a composition: a signal and its non-negative weight.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeightedSignal {
    /// The signal component to evaluate.
    pub signal: ReductionSignal,
    /// The non-negative weight applied to this signal's `[0, 1]` score.
    pub weight: f64,
}
