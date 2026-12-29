// nmf.rs
//
// Non-negative matrix factorization via alternating least squares
// per cookbook § 6.9 / § 8.9.
//
// V ≈ W × H, all three non-negative. Lee-Seung multiplicative
// update rules preserve non-negativity without explicit projection.
//
// Input preconditions (enforced at entry; violations panic):
//   - V is rectangular: every row has the same column count.
//   - All entries of V are finite (no NaN, no Inf).
//   - All entries of V are >= 0 (Lee-Seung theorem requires V >= 0).

mod nmf_alternating_least_squares;
mod nmf_alternating_least_squares_impl;
mod nmf_alternating_least_squares_mat_mul;
mod nmf_alternating_least_squares_reconstruction_error;
mod nmf_factorization;

pub use nmf_alternating_least_squares::NMFAlternatingLeastSquares;
pub use nmf_factorization::NMFFactorization;

#[cfg(test)]
mod tests {
    use super::*;

    fn factorize(v: &[Vec<f32>], rank: usize, max_iterations: usize, seed: u64) -> NMFFactorization {
        NMFAlternatingLeastSquares::factorize(v, rank, max_iterations, 1e-4, seed, "", 0.0)
    }
    const DEFAULT_SEED: u64 = 0xDEADBEEFCAFEBABE;

    #[test]
    fn factor_dimensions() {
        let v = vec![vec![1.0, 1.0], vec![2.0, 2.0], vec![3.0, 3.0]];
        let f = factorize(&v, 2, 100, DEFAULT_SEED);
        assert_eq!(f.w.len(), 3);
        assert_eq!(f.w[0].len(), 2);
        assert_eq!(f.h.len(), 2);
        assert_eq!(f.h[0].len(), 2);
        assert_eq!(f.rank, 2);
        assert!(f.iterations >= 1 && f.iterations <= 100);
    }

    #[test]
    fn factors_are_non_negative() {
        let v = vec![vec![4.0, 1.0, 0.0], vec![1.0, 5.0, 2.0], vec![0.0, 2.0, 6.0]];
        let f = factorize(&v, 2, 100, DEFAULT_SEED);
        for row in &f.w { for value in row { assert!(*value >= 0.0); } }
        for row in &f.h { for value in row { assert!(*value >= 0.0); } }
    }

    #[test]
    fn seed_determinism() {
        let v = vec![vec![4.0, 1.0, 0.0], vec![1.0, 5.0, 2.0], vec![0.0, 2.0, 6.0]];
        let a = factorize(&v, 2, 100, 0xCAFE_F00D);
        let b = factorize(&v, 2, 100, 0xCAFE_F00D);
        assert_eq!(a.w, b.w);
        assert_eq!(a.h, b.h);
        assert_eq!(a.final_error, b.final_error);
    }

    #[test]
    fn reconstruction_error_exact() {
        let v = vec![vec![1.0, 2.0], vec![2.0, 4.0]];
        let w = vec![vec![1.0], vec![2.0]];
        let h = vec![vec![1.0, 2.0]];
        assert_eq!(NMFAlternatingLeastSquares::reconstruction_error(&v, &w, &h), 0.0);
    }

    #[test]
    fn final_error_matches_reconstruction() {
        let v = vec![vec![4.0, 1.0, 0.0], vec![1.0, 5.0, 2.0], vec![0.0, 2.0, 6.0]];
        let f = factorize(&v, 2, 100, DEFAULT_SEED);
        let recomputed = NMFAlternatingLeastSquares::reconstruction_error(&v, &f.w, &f.h);
        assert!((f.final_error - recomputed).abs() < 1e-5);
    }

    #[test]
    fn converges_on_rank_one() {
        let v = vec![vec![1.0, 1.0], vec![2.0, 2.0], vec![3.0, 3.0]];
        let f = factorize(&v, 1, 200, DEFAULT_SEED);
        assert!(f.final_error < 0.5);
    }

    #[test]
    fn all_zero_matrix_accepted() {
        let v = vec![vec![0.0, 0.0, 0.0], vec![0.0, 0.0, 0.0], vec![0.0, 0.0, 0.0]];
        let f = factorize(&v, 1, 100, DEFAULT_SEED);
        assert_eq!(f.w.len(), 3);
        assert_eq!(f.h.len(), 1);
        for row in &f.w { for value in row { assert!(*value >= 0.0); } }
        for row in &f.h { for value in row { assert!(*value >= 0.0); } }
    }

    #[test]
    fn mixed_zero_positive_accepted() {
        let v = vec![vec![1.0, 0.0], vec![0.0, 2.0], vec![3.0, 4.0]];
        let f = factorize(&v, 2, 100, DEFAULT_SEED);
        assert_eq!(f.w.len(), 3);
        assert_eq!(f.h.len(), 2);
        assert_eq!(f.rank, 2);
    }

    #[test]
    fn rank_1_accepted() {
        let v = vec![vec![1.0, 2.0], vec![3.0, 6.0]];
        let f = factorize(&v, 1, 100, DEFAULT_SEED);
        assert_eq!(f.rank, 1);
        assert_eq!(f.w.len(), 2);
        assert_eq!(f.h.len(), 1);
    }

    #[test]
    fn rank_at_upper_bound_accepted() {
        let v = vec![vec![1.0, 2.0], vec![3.0, 4.0], vec![5.0, 6.0]];
        let f = factorize(&v, 2, 100, DEFAULT_SEED);
        assert_eq!(f.rank, 2);
    }

    #[test]
    fn near_zero_entries_accepted() {
        let v = vec![vec![1e-10, 2e-10], vec![3e-10, 4e-10]];
        let f = factorize(&v, 1, 100, DEFAULT_SEED);
        assert_eq!(f.w.len(), 2);
    }

    #[test]
    fn deterministic_across_calls_with_same_seed() {
        let v = vec![vec![4.0, 1.0], vec![1.0, 5.0], vec![2.0, 3.0]];
        let f1 = factorize(&v, 2, 100, 0xABCDEF);
        let f2 = factorize(&v, 2, 100, 0xABCDEF);
        for (r1, r2) in f1.w.iter().zip(&f2.w) {
            for (v1, v2) in r1.iter().zip(r2) { assert_eq!(v1, v2); }
        }
        assert_eq!(f1.final_error, f2.final_error);
    }
}
