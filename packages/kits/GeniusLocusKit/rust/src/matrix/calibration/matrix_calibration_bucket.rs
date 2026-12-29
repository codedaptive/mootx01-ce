// matrix/calibration/matrix_calibration_bucket.rs — one calibration bucket:
// observation count and running success rate.

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MatrixCalibrationBucket {
    pub count: i32,
    pub success_rate: f32,
}

impl MatrixCalibrationBucket {
    /// Apply multiplicative decay to this bucket's observation count.
    ///
    /// `factor` is `0.5^(elapsed_days / half_life_days)`. Reduces the
    /// influence of past observations without changing `success_rate`
    /// (a rate — not a sum; it does not change under decay).
    pub fn apply_decay(&mut self, factor: f64) {
        let decayed = (self.count as f64 * factor).round().max(0.0) as i32;
        self.count = decayed;
    }
}
