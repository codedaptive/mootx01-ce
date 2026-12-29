use super::cross_encoder_session::cross_encoder_session;
use super::OnnxCrossEncoder;
use crate::cross_encoder_session_signature::check_session_signature;
use crate::judge_vitisai::JudgeVitisai;
use fact_extraction_kit::FactExtractionError;
use model_runtime_kit::{ModelComputeUnit, WalkFailure};
use std::path::Path;
use std::sync::Mutex;

impl OnnxCrossEncoder {
    pub fn load(model: &Path, start: ModelComputeUnit, vitisai: Option<&JudgeVitisai>) -> Result<Self, WalkFailure<FactExtractionError>> {
        let session = cross_encoder_session(model, start, vitisai,
            |_, inputs, outputs| check_session_signature(inputs, outputs))?;
        Ok(Self { session: Mutex::new(session) })
    }
}
