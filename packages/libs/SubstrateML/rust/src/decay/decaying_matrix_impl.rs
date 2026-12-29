// decay/decaying_matrix_impl.rs
//
// Inherent impl of `DecayingMatrix`.

use super::DecayingMatrix;

impl DecayingMatrix {
    pub fn new(rows: usize, cols: usize,
               half_life_seconds: f64,
               last_decay_time_seconds: i64) -> Self {
        assert!(rows > 0 && cols > 0, "matrix dimensions must be positive");
        assert!(half_life_seconds > 0.0, "half-life must be positive");
        Self {
            rows,
            cols,
            values: vec![0.0; rows * cols],
            half_life_seconds,
            last_decay_time_seconds,
        }
    }

    #[inline]
    pub fn get(&self, row: usize, col: usize) -> f64 {
        self.values[row * self.cols + col]
    }

    #[inline]
    pub fn set(&mut self, row: usize, col: usize, value: f64) {
        self.values[row * self.cols + col] = value;
    }

    #[inline]
    pub fn add(&mut self, row: usize, col: usize, increment: f64) {
        self.values[row * self.cols + col] += increment;
    }
}
