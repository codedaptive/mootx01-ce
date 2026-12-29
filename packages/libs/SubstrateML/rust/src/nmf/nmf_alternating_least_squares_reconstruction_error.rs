// nmf/nmf_alternating_least_squares_reconstruction_error.rs
//
// The RMS reconstruction error of `NMFAlternatingLeastSquares`
// (mirrors NMFAlternatingLeastSquares+ReconstructionError.swift).

use super::NMFAlternatingLeastSquares;

impl NMFAlternatingLeastSquares {
    pub fn reconstruction_error(v: &[Vec<f32>], w: &[Vec<f32>], h: &[Vec<f32>]) -> f32 {
        let m = v.len();
        let n = v[0].len();
        let r = Self::mat_mul(w, h);
        let mut err = 0.0_f32;
        for i in 0..m {
            for j in 0..n {
                let d = v[i][j] - r[i][j];
                err += d * d;
            }
        }
        (err / (m * n) as f32).sqrt()
    }
}
