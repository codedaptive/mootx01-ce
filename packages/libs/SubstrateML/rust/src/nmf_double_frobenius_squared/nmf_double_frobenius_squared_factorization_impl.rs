// nmf_double_frobenius_squared/nmf_double_frobenius_squared_factorization_impl.rs
//
// Inherent impl of `NMFDoubleFrobeniusSquaredFactorization`.

use super::NMFDoubleFrobeniusSquaredFactorization;

impl NMFDoubleFrobeniusSquaredFactorization {
    /// Loading for one row: the rank-dimensional latent factor vector (row of W).
    pub fn loadings_for_row(&self, row: usize) -> Vec<f64> {
        assert!(row < self.rows, "row out of range");
        (0..self.rank).map(|j| self.w[row * self.rank + j]).collect()
    }
}
