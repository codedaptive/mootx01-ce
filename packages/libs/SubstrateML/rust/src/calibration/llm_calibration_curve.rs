// calibration/llm_calibration_curve.rs
//
// `LLMCalibrationCurve`.

#[derive(Debug, Clone)]
pub struct LLMCalibrationCurve {
    pub bins: Vec<(u32, u32)>,    // (predicted, hit) per bucket
    pub sample_count: u64,
}
