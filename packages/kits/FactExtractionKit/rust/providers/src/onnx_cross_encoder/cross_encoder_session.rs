use crate::judge_vitisai::JudgeVitisai;
use crate::judge_vitisai_options::judge_vitisai_options;
use crate::onnx_graph::{onnx_ladder_session, onnx_runtime_started};
use fact_extraction_kit::FactExtractionError;
use model_runtime_kit::{ModelComputeUnit, WalkFailure};
use ort::session::Session;
use ort::tensor::TensorElementType;
use std::path::Path;

fn invalid(reason: impl std::fmt::Display) -> FactExtractionError {
    FactExtractionError::InvalidRequest(format!("cross-encoder judge: {reason}"))
}

pub(crate) fn cross_encoder_session(
    model: &Path,
    start: ModelComputeUnit,
    vitisai: Option<&JudgeVitisai>,
    check: impl Fn(&Session, &[(&str, Option<TensorElementType>)], &[(&str, Option<TensorElementType>)]) -> Result<(), FactExtractionError>,
) -> Result<Session, WalkFailure<FactExtractionError>> {
    onnx_runtime_started(onnx_runtime_lib::initialize(None))?;
    onnx_ladder_session("cross-encoder judge", start, model, |cache| judge_vitisai_options(vitisai, cache).map_err(invalid),
        invalid, &check)
}
