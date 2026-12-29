// matrix/nmf/matrix_nmf.rs — the matrix-tier NMF entry point: converts the f64
// input and delegates to the substrate f32 NMF.

use substrate_ml::nmf::NMFAlternatingLeastSquares;
use super::MatrixNMFFactorization;

pub struct MatrixNMF;

impl MatrixNMF {
    pub const DEFAULT_MAX_ITERATIONS: usize = 100;
    /// Tolerance on the RMS reconstruction error delta (substrate canonical).
    pub const DEFAULT_TOLERANCE: f32 = 1e-4;

    /// Factorize a flat row-major f64 matrix `o` (shape `rows × cols`)
    /// into W and H factors via the canonical substrate f32 NMF.
    ///
    /// The input `o` is accepted as f64 for compatibility with callers that
    /// build co-occurrence matrices in f64 precision. Values are converted to
    /// f32 before delegation to `NMFAlternatingLeastSquares`.
    ///
    /// The parked f64/Frobenius² algorithm is available in the substrate as
    /// `NMFDoubleFrobeniusSquared` (NOT for production).
    pub fn factorize(
        o: &[f64],
        rows: usize,
        cols: usize,
        k: usize,
        seed: u64,
        max_iterations: usize,
        tolerance: f32,
    ) -> MatrixNMFFactorization {
        assert_eq!(o.len(), rows * cols, "o shape mismatch");
        assert!(k > 0, "k must be positive");

        // Convert flat f64 row-major to nested Vec<Vec<f32>> for the substrate.
        let v: Vec<Vec<f32>> = (0..rows)
            .map(|row| {
                (0..cols)
                    .map(|col| o[row * cols + col] as f32)
                    .collect()
            })
            .collect();

        let result = NMFAlternatingLeastSquares::factorize(
            &v,
            k,
            max_iterations,
            tolerance,
            seed,
            "",    // estate tag — GLK matrix-tier calls do not emit telemetry from this layer
            0.0,
        );

        // Flatten substrate nested W and H to flat row-major f32.
        let w: Vec<f32> = result.w.iter().flat_map(|row| row.iter().copied()).collect();
        let h: Vec<f32> = result.h.iter().flat_map(|row| row.iter().copied()).collect();

        MatrixNMFFactorization {
            w,
            h,
            rows,
            cols,
            k,
            reconstruction_error: result.final_error,
        }
    }
}
