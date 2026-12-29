// nmf_double_frobenius_squared/nmf_double_frobenius_squared_impl.rs
//
// Inherent impl of `NMFDoubleFrobeniusSquared`.

use super::epsilon::EPSILON;
use super::mat_mul::mat_mul;
use super::mat_mul_transpose_left::mat_mul_transpose_left;
use super::mat_mul_transpose_right::mat_mul_transpose_right;
use super::rng::Rng;
use super::{frobenius_squared, NMFDoubleFrobeniusSquared, NMFDoubleFrobeniusSquaredFactorization};

impl NMFDoubleFrobeniusSquared {
    /// Default convergence iteration cap.
    pub const DEFAULT_MAX_ITERATIONS: usize = 100;

    /// Convergence tolerance on the Frobenius² delta `|last_error - err|`.
    /// Note: this is NOT the same criterion as `NMFAlternatingLeastSquares`,
    /// which converges on RMS error delta.
    pub const DEFAULT_TOLERANCE: f64 = 1e-6;

    /// Factorize a dense `rows × cols` row-major non-negative matrix `o`
    /// into W (`rows × rank`) and H (`rank × cols`) with W, H ≥ 0.
    ///
    /// !! PRODUCTION GATE — NOT FOR PRODUCTION USE !!
    ///
    /// The `seed` controls the deterministic SplitMix64 initial fill; two
    /// replicas running on the same input with the same seed produce
    /// bit-identical factorizations across implementations.
    ///
    /// The canonical production variant is
    /// `NMFAlternatingLeastSquares::factorize`.
    pub fn factorize(
        o: &[f64],
        rows: usize,
        cols: usize,
        rank: usize,
        seed: u64,
        max_iterations: usize,
        tolerance: f64,
    ) -> NMFDoubleFrobeniusSquaredFactorization {
        assert_eq!(o.len(), rows * cols, "o shape mismatch");
        assert!(rank > 0, "rank must be positive");
        assert!(rows > 0, "rows must be positive");
        assert!(cols > 0, "cols must be positive");

        // SplitMix64 with floored init: max(raw, 1e-3). The floor prevents
        // exact-zero initial cells from sticking at zero under the
        // multiplicative update. Initialization is bit-distinct from the canonical
        // NMFAlternatingLeastSquares path (16 low bits, no floor): the floor and the
        // 53-high-bit draw are what make it so.
        let mut rng = Rng { state: seed };
        let mut w: Vec<f64> = (0..rows * rank).map(|_| rng.next_unit_nonneg()).collect();
        let mut h: Vec<f64> = (0..rank * cols).map(|_| rng.next_unit_nonneg()).collect();

        let mut last_error = f64::INFINITY;
        let mut iterations = 0usize;

        for it in 0..max_iterations {
            iterations = it + 1;

            // H ← H ⊙ (Wᵀ·O) / (Wᵀ·W·H + ε)
            let wt_o = mat_mul_transpose_left(&w, rows, rank, o, rows, cols);  // rank × cols
            let wt_w = mat_mul_transpose_left(&w, rows, rank, &w, rows, rank); // rank × rank
            let wt_w_h = mat_mul(&wt_w, rank, rank, &h, rank, cols);           // rank × cols
            for i in 0..h.len() {
                h[i] = h[i] * wt_o[i] / (wt_w_h[i] + EPSILON);
            }

            // W ← W ⊙ (O·Hᵀ) / (W·H·Hᵀ + ε)
            let o_ht = mat_mul_transpose_right(o, rows, cols, &h, rank, cols); // rows × rank
            let h_ht = mat_mul_transpose_right(&h, rank, cols, &h, rank, cols); // rank × rank
            let w_h_ht = mat_mul(&w, rows, rank, &h_ht, rank, rank);           // rows × rank
            for i in 0..w.len() {
                w[i] = w[i] * o_ht[i] / (w_h_ht[i] + EPSILON);
            }

            // Convergence check: Frobenius² delta (NOT RMS).
            let err = frobenius_squared(o, rows, cols, &w, &h, rank);
            if (last_error - err).abs() < tolerance {
                last_error = err;
                break;
            }
            last_error = err;
        }

        NMFDoubleFrobeniusSquaredFactorization {
            w,
            h,
            rows,
            cols,
            rank,
            reconstruction_error: last_error,
            iterations,
        }
    }
}
