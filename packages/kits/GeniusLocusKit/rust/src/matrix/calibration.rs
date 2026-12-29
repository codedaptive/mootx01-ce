// matrix/calibration.rs — per-model LLM calibration curves.
//
// Cookbook §6.6. Twenty equal-width buckets over [0, 1) record count
// and rolling success rate; `calibrate` deflates a claimed confidence
// to the bucket's empirical rate.
//
// Decay (math treatise §8):
//   Observations lose influence over time via a 30-day half-life.
//   Decay is lazy — applied at write time via `apply_decay` on
//   `MatrixCalibrationCurve`, then `record_with_decay` on
//   `MatrixCalibrationRegistry`. `update_timestamps` stores the
//   last-record time per model so elapsed days can be computed.

mod matrix_calibration_bucket;
mod matrix_calibration_curve;
mod matrix_calibration_outcome;
mod matrix_calibration_registry;

pub use matrix_calibration_bucket::MatrixCalibrationBucket;
pub use matrix_calibration_curve::MatrixCalibrationCurve;
pub use matrix_calibration_outcome::MatrixCalibrationOutcome;
pub use matrix_calibration_registry::MatrixCalibrationRegistry;
