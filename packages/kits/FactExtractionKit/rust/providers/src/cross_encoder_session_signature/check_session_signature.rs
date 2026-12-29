//! `check_session_signature`: accepts only the judge's ONNX graph signature.
use super::NOT_THE_JUDGE_SIGNATURE;
use fact_extraction_kit::FactExtractionError;
use ort::tensor::TensorElementType;

/// `inputs` and `outputs` as (name, tensor element type) pairs, `None` for a
/// value that is not a tensor. Accepted only when the inputs are exactly
/// `input_ids` and `attention_mask` (int64, in either order) and the outputs
/// exactly `p_true` (float32); anything missing, extra, renamed or of another
/// type is `InvalidRequest` (`NOT_THE_JUDGE_SIGNATURE`).
pub fn check_session_signature(
    inputs: &[(&str, Option<TensorElementType>)],
    outputs: &[(&str, Option<TensorElementType>)],
) -> Result<(), FactExtractionError> {
    let int64 = Some(TensorElementType::Int64);
    let inputs_match = matches!(inputs, [a, b] if (*a == ("input_ids", int64) && *b == ("attention_mask", int64))
        || (*a == ("attention_mask", int64) && *b == ("input_ids", int64)));
    let outputs_match = outputs == [("p_true", Some(TensorElementType::Float32))];
    if inputs_match && outputs_match {
        Ok(())
    } else {
        Err(FactExtractionError::InvalidRequest(NOT_THE_JUDGE_SIGNATURE.into()))
    }
}

#[cfg(test)]
#[path = "check_session_signature_tests.rs"]
mod tests;
