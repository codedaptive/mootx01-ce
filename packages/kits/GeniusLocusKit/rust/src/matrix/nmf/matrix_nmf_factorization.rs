// matrix/nmf/matrix_nmf_factorization.rs — the W and H factors and RMS error of
// one NMF pass.

/// Output of one GLK NMF factorization pass.
///
/// Factor matrices hold f32 values from the canonical substrate
/// `NMFAlternatingLeastSquares`. Reconstruction error is the RMS metric:
/// `sqrt(||O - W·H||² / (m·n))`.
#[derive(Clone, Debug, PartialEq)]
pub struct MatrixNMFFactorization {
    /// W matrix, row-major, shape `rows × rank`. f32.
    pub w: Vec<f32>,
    /// H matrix, row-major, shape `rank × cols`. f32.
    pub h: Vec<f32>,
    pub rows: usize,
    pub cols: usize,
    pub k: usize,
    /// RMS reconstruction error `sqrt(||O - W·H||² / (rows·cols))`.
    /// Normalized RMS (the substrate canonical metric), distinct from the
    /// raw Frobenius² of the parked f64 variant.
    pub reconstruction_error: f32,
}

impl MatrixNMFFactorization {
    /// Loading for one row: the k-dimensional latent factor vector (f32).
    pub fn loadings_for_row(&self, row: usize) -> Vec<f32> {
        assert!(row < self.rows, "row out of range");
        (0..self.k).map(|j| self.w[row * self.k + j]).collect()
    }
}
