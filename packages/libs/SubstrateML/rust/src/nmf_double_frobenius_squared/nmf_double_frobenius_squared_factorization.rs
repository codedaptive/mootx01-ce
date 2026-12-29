// nmf_double_frobenius_squared/nmf_double_frobenius_squared_factorization.rs
//
// `NMFDoubleFrobeniusSquaredFactorization`: Output of one `NMFDoubleFrobeniusSquared::factorize` pass.

/// Output of one `NMFDoubleFrobeniusSquared::factorize` pass.
///
/// All factor matrices are f64, matching the double-precision algorithm.
/// The reconstruction error is the raw Frobenius² value `||O - W·H||_F^2`,
/// NOT the normalized RMS.
///
/// NOTE: This is the experimental f64 variant. For production use, see
/// `NMFFactorization` (the result type of `NMFAlternatingLeastSquares`)
/// which uses f32 and RMS error.
#[derive(Clone, Debug, PartialEq)]
pub struct NMFDoubleFrobeniusSquaredFactorization {
    /// W matrix, row-major, shape `rows × rank`. f64 — experimental variant.
    pub w: Vec<f64>,
    /// H matrix, row-major, shape `rank × cols`. f64 — experimental variant.
    pub h: Vec<f64>,
    pub rows: usize,
    pub cols: usize,
    pub rank: usize,
    /// Reconstruction error `||O - W·H||_F^2` (raw Frobenius squared, NOT RMS).
    pub reconstruction_error: f64,
    /// Number of multiplicative-update iterations executed.
    pub iterations: usize,
}
