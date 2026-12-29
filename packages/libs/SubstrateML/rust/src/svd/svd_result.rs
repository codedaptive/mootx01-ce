// svd/svd_result.rs
//
// `SvdResult`: the U, singular values and Vt of one decomposition.

/// Result of a JacobiSvd decomposition: A ≈ U · diag(singular_values) · Vt.
#[derive(Debug, Clone)]
pub struct SvdResult {
    /// Left singular vectors, row-major m × rank.
    pub u: Vec<Vec<f32>>,
    /// Singular values in non-increasing order (all ≥ 0).
    pub singular_values: Vec<f32>,
    /// Right singular vectors (Vᵀ), row-major rank × n.
    /// Row i is the i-th right singular vector.
    pub vt: Vec<Vec<f32>>,
    /// Requested truncation rank k.
    pub rank: usize,
}
