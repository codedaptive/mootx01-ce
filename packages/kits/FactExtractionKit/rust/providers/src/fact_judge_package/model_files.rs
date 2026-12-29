use super::support::invalid;
use super::verified_before_load::verified_before_load;
use super::verify_files::verify_files;
use super::{CROSS_ENCODER_ARCHITECTURE, CROSS_ENCODER_V2_ARCHITECTURE};
use crate::cross_encoder_judge::{CrossEncoderJudge, CrossEncoderTokenizer};
use crate::cross_encoder_v2_head::CrossEncoderV2Head;
use crate::judge_vitisai::JudgeVitisai;
use crate::onnx_cross_encoder::OnnxCrossEncoder;
use crate::onnx_cross_encoder_v2::OnnxCrossEncoderV2;
use fact_extraction_kit::{FactExtractionError, FactJudge};
use model_runtime_kit::{ModelComputeUnit, WalkFailure};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

/// A model that cannot load makes the package invalid, as Swift's init throws
/// it: a load-time `InferenceFailed` (a tensor read) is reported as
/// `InvalidRequest`; every other error is kept.
pub(super) fn load_failure_is_invalid(error: FactExtractionError) -> FactExtractionError {
    match error {
        FactExtractionError::InferenceFailed(reason) => FactExtractionError::InvalidRequest(reason),
        other => other,
    }
}

pub(super) fn check_model_files(directory: &Path, architecture: &str, files: &BTreeMap<String, String>) -> Result<(), FactExtractionError> {
    let tokenizer = directory.join(&files["tokenizer"]);
    match architecture {
        CROSS_ENCODER_ARCHITECTURE | CROSS_ENCODER_V2_ARCHITECTURE => CrossEncoderTokenizer::load(&tokenizer).map(|_| ()),
        _ => Err(invalid("unsupported judge architecture")),
    }
    .map_err(load_failure_is_invalid)
}

pub(super) fn model_judge(
    directory: &Path,
    architecture: &str,
    files: &BTreeMap<String, String>,
    files_sha256: &BTreeMap<String, String>,
    max_tokens: usize,
    cross_encoder_v2: Option<CrossEncoderV2Head>,
    start: ModelComputeUnit,
    vitisai: Option<JudgeVitisai>,
) -> Result<Arc<dyn FactJudge>, WalkFailure<FactExtractionError>> {
    let path = |role: &str| directory.join(&files[role]);
    let (root, pins) = (directory.to_path_buf(), files_sha256.clone());
    let verify = move || verified_before_load(|| verify_files(&root, &pins), || Ok(()));
    let judge = match (architecture, cross_encoder_v2) {
        (CROSS_ENCODER_ARCHITECTURE, _) => CrossEncoderJudge::load(&path("model"), &path("tokenizer"), max_tokens,
            move |model| Ok(Arc::new(OnnxCrossEncoder::load(model, start, vitisai.as_ref())?)), verify),
        (CROSS_ENCODER_V2_ARCHITECTURE, Some(head)) => CrossEncoderJudge::load(&path("model"), &path("tokenizer"), max_tokens,
            move |model| Ok(Arc::new(OnnxCrossEncoderV2::load(model, max_tokens, head, start, vitisai.as_ref())?)), verify),
        _ => return Err(WalkFailure::Failed(invalid("unsupported judge architecture"))),
    };
    Ok(Arc::new(judge.map_err(|failure| match failure {
        WalkFailure::Failed(error) => WalkFailure::Failed(load_failure_is_invalid(error)),
        unloaded => unloaded,
    })?))
}
