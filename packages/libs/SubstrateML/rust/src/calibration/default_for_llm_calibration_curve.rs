// calibration/default_for_llm_calibration_curve.rs
//
// `Default` for `LLMCalibrationCurve`.

use super::LLMCalibrationCurve;

impl Default for LLMCalibrationCurve {
    fn default() -> Self { Self::new() }
}
