use super::OnnxCrossEncoderV2;
use crate::cross_encoder_session_signature::check_v2_session_signature;
use crate::cross_encoder_v2_head::CrossEncoderV2Head;
use crate::judge_vitisai::JudgeVitisai;
use crate::onnx_cross_encoder::cross_encoder_session;
use crate::onnx_graph::onnx_element_type;
use fact_extraction_kit::FactExtractionError;
use model_runtime_kit::{ModelComputeUnit, WalkFailure};
use std::path::Path;
use std::sync::Mutex;

impl OnnxCrossEncoderV2 {
    pub fn load(
        model: &Path,
        max_tokens: usize,
        head: CrossEncoderV2Head,
        start: ModelComputeUnit,
        vitisai: Option<&JudgeVitisai>,
    ) -> Result<Self, WalkFailure<FactExtractionError>> {
        let session = cross_encoder_session(model, start, vitisai, |session, _, _| {
            let inputs: Vec<_> = session.inputs.iter()
                .map(|i| (i.name.as_str(), onnx_element_type(&i.input_type), i.input_type.tensor_shape().map(|s| &**s)))
                .collect();
            let outputs: Vec<_> = session.outputs.iter()
                .map(|o| (o.name.as_str(), onnx_element_type(&o.output_type), o.output_type.tensor_shape().map(|s| &**s)))
                .collect();
            check_v2_session_signature(&inputs, &outputs, max_tokens, head.scores_columns)
        })?;
        Ok(Self { session: Mutex::new(session), head })
    }
}
