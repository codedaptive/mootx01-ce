//! The dataset column-entropy output type.

use neuron_kit::ComplexityResult;

/// Output of a single- or two-column entropy computation.
#[derive(Debug, Clone, PartialEq)]
pub struct ColumnEntropyOutput {
    /// Entropy (and optional mutual information) from `neuron_kit::complexity`.
    /// `result.entropy_a` is the entropy of `column_a`. `result.entropy_b` and
    /// `result.mutual_information` are `Some` only when `column_b` was supplied.
    pub result: ComplexityResult,
    /// Number of non-null values included in the entropy computation.
    /// For the two-column case this is the count of rows where BOTH columns
    /// are non-null.
    pub non_null_count: usize,
    /// Number of values (rows) excluded because at least one column was `None`.
    pub null_count: usize,
}
