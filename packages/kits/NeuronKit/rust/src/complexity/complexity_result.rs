// complexity/complexity_result.rs
//
// The `ComplexityResult` struct.

/// Shannon entropy and mutual information over topic-count distributions.
#[derive(Debug, Clone, PartialEq)]
pub struct ComplexityResult {
    /// Shannon entropy of distribution A in bits.
    pub entropy_a: f32,
    /// Shannon entropy of distribution B in bits; None when counts_b is not provided.
    pub entropy_b: Option<f32>,
    /// Mutual information between A and B in bits; None when joint is not provided.
    pub mutual_information: Option<f32>,
}
