// matrix/calibration/matrix_calibration_registry.rs — calibration curves per
// model id, with the last-record timestamps that drive decay.

use std::collections::HashMap;

use super::{MatrixCalibrationCurve, MatrixCalibrationOutcome};

/// Per-model registry. Keyed by stable model id.
///
/// `update_timestamps` stores the last-record time per model as seconds
/// since Unix epoch, used by `record_with_decay` to compute elapsed days
/// for the lazy decay pass.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MatrixCalibrationRegistry {
    pub curves: HashMap<String, MatrixCalibrationCurve>,
    pub update_timestamps: HashMap<String, f64>,
}

impl MatrixCalibrationRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record(
        &mut self,
        model_id: &str,
        claimed_confidence: f32,
        outcome: MatrixCalibrationOutcome,
    ) {
        let curve = self.curves.entry(model_id.to_string()).or_default();
        curve.record(claimed_confidence, outcome);
    }

    pub fn calibrate(&self, model_id: &str, claimed_confidence: f32) -> f32 {
        match self.curves.get(model_id) {
            Some(curve) => curve.calibrate(claimed_confidence),
            None => claimed_confidence,
        }
    }

    /// Apply half-life decay (`half_life_days`) then record one observation.
    ///
    /// Decay is computed from the last-recorded timestamp for `model_id`
    /// and the supplied `now_unix_secs`. If this is the first observation
    /// for the model, no decay is applied. After recording, `update_timestamps`
    /// is advanced to `now_unix_secs` so the next call's decay window starts here.
    pub fn record_with_decay(
        &mut self,
        model_id: &str,
        claimed_confidence: f32,
        outcome: MatrixCalibrationOutcome,
        now_unix_secs: f64,
        half_life_days: f64,
    ) {
        let curve = self.curves.entry(model_id.to_string()).or_default();

        // Apply decay proportional to elapsed time since last update.
        if let Some(&last_ts) = self.update_timestamps.get(model_id) {
            let elapsed_days = (now_unix_secs - last_ts) / 86_400.0;
            curve.apply_decay(elapsed_days, half_life_days);
        }

        curve.record(claimed_confidence, outcome);
        self.update_timestamps.insert(model_id.to_string(), now_unix_secs);
    }
}
