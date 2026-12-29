// nmf/nmf_alternating_least_squares_mat_mul.rs
//
// The matrix products of `NMFAlternatingLeastSquares` (mirrors NMFAlternatingLeastSquares+MatMul.swift).

use super::NMFAlternatingLeastSquares;

impl NMFAlternatingLeastSquares {
    /// C = A × B
    pub fn mat_mul(a: &[Vec<f32>], b: &[Vec<f32>]) -> Vec<Vec<f32>> {
        let m = a.len();
        let k_dim = a[0].len();
        let n = b[0].len();
        let mut c = vec![vec![0.0_f32; n]; m];
        for i in 0..m {
            for k in 0..k_dim {
                let a_ik = a[i][k];
                for j in 0..n {
                    c[i][j] += a_ik * b[k][j];
                }
            }
        }
        c
    }

    /// C = Aᵀ × B (A is m×k, B is m×n)
    pub fn mat_mul_atb(a: &[Vec<f32>], b: &[Vec<f32>]) -> Vec<Vec<f32>> {
        let m = a.len();
        let k_dim = a[0].len();
        let n = b[0].len();
        assert_eq!(b.len(), m);
        let mut c = vec![vec![0.0_f32; n]; k_dim];
        for i in 0..m {
            for k in 0..k_dim {
                let a_ik = a[i][k];
                for j in 0..n {
                    c[k][j] += a_ik * b[i][j];
                }
            }
        }
        c
    }

    /// C = A × Bᵀ (A is m×k, B is n×k)
    pub fn mat_mul_abt(a: &[Vec<f32>], b: &[Vec<f32>]) -> Vec<Vec<f32>> {
        let m = a.len();
        let k_dim = a[0].len();
        let n = b.len();
        assert_eq!(b[0].len(), k_dim);
        let mut c = vec![vec![0.0_f32; n]; m];
        for i in 0..m {
            for j in 0..n {
                let mut sum = 0.0_f32;
                for k in 0..k_dim {
                    sum += a[i][k] * b[j][k];
                }
                c[i][j] = sum;
            }
        }
        c
    }
}
