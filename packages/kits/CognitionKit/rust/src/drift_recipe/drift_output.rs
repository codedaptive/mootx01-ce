use neuron_kit::DriftScore;

/// Drift between the two time windows, with each window's size.
#[derive(Debug, Clone, PartialEq)]
pub struct DriftOutput {
    pub drift: DriftScore,
    pub before_count: usize,
    pub after_count: usize,
}
