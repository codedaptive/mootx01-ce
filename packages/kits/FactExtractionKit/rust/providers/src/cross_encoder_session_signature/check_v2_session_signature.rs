use super::NOT_THE_V2_JUDGE_SIGNATURE;
use crate::onnx_graph::{check_onnx_signature, ARCTIC_INPUTS};
use fact_extraction_kit::FactExtractionError;
use ort::tensor::TensorElementType;

fn rank_two(shape: Option<&[i64]>, fixed: [usize; 2], dynamic: bool) -> bool {
    matches!(shape, Some(dims) if dims.len() == 2
        && dims.iter().zip(fixed).all(|(&dim, want)| (dynamic && dim < 0) || usize::try_from(dim) == Ok(want)))
}

fn typed<'a>(
    values: &[(&'a str, Option<TensorElementType>, Option<&[i64]>)],
) -> Vec<(&'a str, Option<TensorElementType>)> {
    values.iter().map(|&(name, ty, _)| (name, ty)).collect()
}

pub fn check_v2_session_signature(
    inputs: &[(&str, Option<TensorElementType>, Option<&[i64]>)],
    outputs: &[(&str, Option<TensorElementType>, Option<&[i64]>)],
    max_tokens: usize,
    scores_columns: usize,
) -> Result<(), FactExtractionError> {
    let shaped = inputs.iter().all(|&(_, _, shape)| rank_two(shape, [1, max_tokens], false))
        && matches!(outputs, [(_, _, shape)] if rank_two(*shape, [1, scores_columns], true));
    if shaped && check_onnx_signature(&typed(inputs), &typed(outputs), &ARCTIC_INPUTS, "logits") {
        Ok(())
    } else {
        Err(FactExtractionError::InvalidRequest(NOT_THE_V2_JUDGE_SIGNATURE.into()))
    }
}

#[cfg(test)]
#[path = "check_v2_session_signature_tests.rs"]
mod tests;
