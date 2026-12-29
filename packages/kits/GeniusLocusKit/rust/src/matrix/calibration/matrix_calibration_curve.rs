// matrix/calibration/matrix_calibration_curve.rs — one model's twenty-bucket
// calibration curve with lazy half-life decay.

use substrate_ml::decay::decay_factor;

use super::{MatrixCalibrationBucket, MatrixCalibrationOutcome};

/// Per-model calibration curve. 20 buckets per cookbook §6.6.
#[derive(Clone, Debug, PartialEq)]
pub struct MatrixCalibrationCurve {
    pub buckets: Vec<MatrixCalibrationBucket>,
}

impl MatrixCalibrationCurve {
    pub const BUCKET_COUNT: usize = 20;

    pub fn new() -> Self {
        Self {
            buckets: vec![MatrixCalibrationBucket::default(); Self::BUCKET_COUNT],
        }
    }

    pub fn record(&mut self, claimed_confidence: f32, outcome: MatrixCalibrationOutcome) {
        let clamped = claimed_confidence.clamp(0.0, 0.99999);
        let idx = ((clamped * Self::BUCKET_COUNT as f32) as usize).min(Self::BUCKET_COUNT - 1);
        let bucket = &mut self.buckets[idx];
        let old_count = bucket.count as f32;
        bucket.count = bucket.count.saturating_add(1);
        let outcome_bit: f32 = match outcome {
            MatrixCalibrationOutcome::Success => 1.0,
            MatrixCalibrationOutcome::Failure => 0.0,
        };
        // Running mean: new = (old * (n-1) + outcome) / n.
        bucket.success_rate = (bucket.success_rate * old_count + outcome_bit) / bucket.count as f32;
    }

    pub fn calibrate(&self, claimed_confidence: f32) -> f32 {
        let clamped = claimed_confidence.clamp(0.0, 0.99999);
        let idx = ((clamped * Self::BUCKET_COUNT as f32) as usize).min(Self::BUCKET_COUNT - 1);
        let bucket = &self.buckets[idx];
        if bucket.count > 0 {
            bucket.success_rate
        } else {
            claimed_confidence
        }
    }

    /// Apply multiplicative decay to all buckets.
    ///
    /// `elapsed_days` is time since last update. Decay is skipped for
    /// sub-day intervals to avoid floating-point noise. `half_life_days`
    /// defaults to 30 per math treatise §8. The factor comes from
    /// `substrate_ml::decay::decay_factor`, the one half-life formula every
    /// decaying surface shares; days convert to seconds here
    /// because that function works in seconds.
    pub fn apply_decay(&mut self, elapsed_days: f64, half_life_days: f64) {
        if elapsed_days < 1.0 {
            return;
        }
        let factor = decay_factor(elapsed_days * 86_400.0, half_life_days * 86_400.0);
        for bucket in &mut self.buckets {
            bucket.apply_decay(factor);
        }
    }
}

impl Default for MatrixCalibrationCurve {
    fn default() -> Self {
        Self::new()
    }
}
