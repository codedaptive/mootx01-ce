use neuron_kit::ComplexityResult;

/// Complexity recipe output: the Shannon entropy result and how many
/// drawers were recalled.
#[derive(Debug, Clone, PartialEq)]
pub struct ComplexityOutput {
    pub result: ComplexityResult,
    /// Number of drawers in the recalled set.
    pub total_count: usize,
}
