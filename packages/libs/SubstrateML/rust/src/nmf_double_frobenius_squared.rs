// nmf_double_frobenius_squared.rs
//
// Double-precision NMF with Frobenius-squared (||O - WH||_F^2) convergence
// criterion and floored initialization.
//
// !! PRODUCTION GATE — NOT FOR PRODUCTION USE !!
//
// This variant is experimental and is benchmarked against the canonical f32/RMS
// `NMFAlternatingLeastSquares` (SUBSTRATEML_SPEC § 5.4b).
//
// DO NOT WIRE ANY PRODUCTION CONSUMER TO THIS VARIANT.
// It must pass `docs/validation/substrate_math_performance/` benchmarking
// (iteration count to convergence, wall-time, memory, recall-quality impact)
// against `NMFAlternatingLeastSquares` before any consumer may use it.
//
// Any SIMD, BLAS, or NEON acceleration for this f64 variant also carries
// FMA-divergence risk and is itself subject to perf-eval-before-production
// (the scalar path is the gated floor; do NOT ship vectorised paths for this
// variant without separate benchmarking).
//
// CORRECTNESS CONFORMANCE: Despite the production gate, this implementation
// is conformance-gated: the scalar path must produce bit-identical output given
// identical inputs. Conformance vector: `nmf_double_frobenius_squared.json`.
//
// Algorithm:
//   Multiplicative Lee-Seung updates, f64 arithmetic.
//   Convergence: |last_error - err| < tolerance (Frobenius² delta, not RMS).
//   Init: SplitMix64 top-53-bit draw, floored to 1e-3 on every cell.
//   ε: 1e-9 added to denominators.
//
// Spec cross-reference: SUBSTRATEML_SPEC.md § 5.4b
//
// Used by: nobody in production — see gate above.
//
// This root is over 150 lines only because of its inline tests.

mod epsilon;
mod frobenius_squared;
mod mat_mul;
mod mat_mul_transpose_left;
mod mat_mul_transpose_right;
mod nmf_double_frobenius_squared_factorization;
mod nmf_double_frobenius_squared_factorization_impl;
mod nmf_double_frobenius_squared_impl;
mod rng;
mod rng_impl;

pub use nmf_double_frobenius_squared_factorization::NMFDoubleFrobeniusSquaredFactorization;
pub(crate) use frobenius_squared::frobenius_squared;

/// Double-precision NMF using Frobenius-squared convergence criterion.
///
/// !! PRODUCTION GATE — NOT FOR PRODUCTION USE !!
///
/// This is the experimental f64/Frobenius² variant (SUBSTRATEML_SPEC § 5.4b),
/// not validated for production.
///
/// For all production use, call `NMFAlternatingLeastSquares::factorize` instead.
pub struct NMFDoubleFrobeniusSquared;

// MARK: - Tests

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conformance_2_x_3_rank_2_canonical_seed() {
        let f = NMFDoubleFrobeniusSquared::factorize(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0], 2, 3, 2, 0xC0FFEE_BABE_BEEF, 100, 1e-6);
        let expected_w = [4602465361513043642, 4593766770366977732, 4605722911112632657, 4612419604414596566];
        let expected_h = [4610627333865788969, 4615981999002032526, 4618482759899252455, 4607560704718651574, 4604853887617463912, 4600969095618859142];
        for (value, bits) in f.w.iter().zip(expected_w) { assert_eq!(value.to_bits(), bits); }
        for (value, bits) in f.h.iter().zip(expected_h) { assert_eq!(value.to_bits(), bits); }
        assert_eq!(f.reconstruction_error.to_bits(), 4531103906867295372);
        assert_eq!(f.iterations, 75);
    }

    #[test]
    fn result_carries_correct_shape() {
        let f = NMFDoubleFrobeniusSquared::factorize(&[4.0, 1.0, 1.0, 5.0], 2, 2, 1, 0xC0FFEE_BABE_BEEF, 100, 1e-6);
        assert_eq!(f.rows, 2);
        assert_eq!(f.cols, 2);
        assert_eq!(f.rank, 1);
        assert_eq!(f.w.len(), 2 * 1);
        assert_eq!(f.h.len(), 1 * 2);
    }

    #[test]
    fn non_negativity_invariant() {
        let f = NMFDoubleFrobeniusSquared::factorize(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0], 2, 3, 2, 0xC0FFEE_BABE_BEEF, 100, 1e-6);
        for v in f.w { assert!(v >= 0.0); }
        for v in f.h { assert!(v >= 0.0); }
    }

    #[test]
    fn different_seeds_different_output() {
        let o = [4.0, 1.0, 1.0, 5.0];
        let a = NMFDoubleFrobeniusSquared::factorize(&o, 2, 2, 1, 1, 100, 1e-6);
        let b = NMFDoubleFrobeniusSquared::factorize(&o, 2, 2, 1, 2, 100, 1e-6);
        assert!(a.w != b.w || a.h != b.h);
    }

    /// Verify that the canonical 2×2 k=1 factorization matches the
    /// pinned conformance vector (nmf_double_frobenius_squared.json case 1).
    /// Bit-identical to the scalar reference.
    #[test]
    fn conformance_2x2_k1_canonical_seed() {
        // nmf_double_frobenius_squared.json vector 1
        // seed = 0xC0_FFEE_BABE_BEEF, o = [4,1,1,5], rows=2, cols=2, rank=1
        let o = [4.0f64, 1.0, 1.0, 5.0];
        let f = NMFDoubleFrobeniusSquared::factorize(
            &o, 2, 2, 1, 0xC0_FFEE_BABE_BEEF, 100, 1e-6,
        );
        // W bits pinned from the scalar reference.
        assert_eq!(f.w[0].to_bits(), 4603661257158336504, "W[0] bit mismatch");
        assert_eq!(f.w[1].to_bits(), 4607051107372252721, "W[1] bit mismatch");
        // H bits pinned.
        assert_eq!(f.h[0].to_bits(), 4612924100901497531, "H[0] bit mismatch");
        assert_eq!(f.h[1].to_bits(), 4616330521827979722, "H[1] bit mismatch");
        // Reconstruction error bit-pinned.
        assert_eq!(
            f.reconstruction_error.to_bits(),
            4622628467456029591,
            "err bit mismatch"
        );
        assert_eq!(f.iterations, 8);
    }

    /// Determinism: same seed produces identical W and H.
    #[test]
    fn deterministic_across_calls_same_seed() {
        let o = [1.0f64, 2.0, 3.0, 4.0];
        let a = NMFDoubleFrobeniusSquared::factorize(&o, 2, 2, 2, 42, 20, 1e-6);
        let b = NMFDoubleFrobeniusSquared::factorize(&o, 2, 2, 2, 42, 20, 1e-6);
        assert_eq!(a.w, b.w);
        assert_eq!(a.h, b.h);
        assert_eq!(a.reconstruction_error, b.reconstruction_error);
    }

    /// Rank-1 factorization of a rank-1 matrix converges to low error.
    #[test]
    fn rank1_matrix_low_reconstruction_error() {
        // Perfect rank-1 matrix: o = [1,2,3; 2,4,6; 3,6,9]
        let o = [1.0f64, 2.0, 3.0, 2.0, 4.0, 6.0, 3.0, 6.0, 9.0];
        let f = NMFDoubleFrobeniusSquared::factorize(&o, 3, 3, 1, 0xC0_FFEE_BABE_BEEF, 200, 1e-9);
        // Frobenius² error should be very small for a perfect rank-1 input.
        assert!(
            f.reconstruction_error < 1e-6,
            "expected low error for rank-1 input, got {}",
            f.reconstruction_error
        );
        assert_eq!(f.loadings_for_row(0).len(), 1);
    }

    /// Loadings-for-row returns the correct W row.
    #[test]
    fn loadings_for_row_returns_w_row() {
        let o = [4.0f64, 1.0, 1.0, 5.0];
        let f = NMFDoubleFrobeniusSquared::factorize(
            &o, 2, 2, 1, 0xC0_FFEE_BABE_BEEF, 100, 1e-6,
        );
        let l = f.loadings_for_row(0);
        assert_eq!(l.len(), 1);
        assert_eq!(l[0].to_bits(), f.w[0].to_bits());
    }
}
