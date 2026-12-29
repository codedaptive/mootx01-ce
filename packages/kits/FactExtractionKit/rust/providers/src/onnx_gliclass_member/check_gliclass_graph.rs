use super::{member_inputs, INVALID_MEMBER};
use crate::onnx_graph::check_onnx_signature;
use ort::tensor::TensorElementType;

pub(super) fn check_gliclass_graph(
    inputs: &[(&str, Option<TensorElementType>)],
    outputs: &[(&str, Option<TensorElementType>)],
    logits_width: Option<i64>,
    labels: usize,
    text_features: bool,
) -> Result<(), String> {
    let wide_enough = match logits_width.map(usize::try_from) {
        Some(Ok(width)) => width >= labels,
        _ => true,
    };
    if wide_enough && check_onnx_signature(inputs, outputs, member_inputs(text_features), "logits") {
        Ok(())
    } else {
        Err(INVALID_MEMBER.into())
    }
}

#[cfg(test)]
#[path = "check_gliclass_graph_tests.rs"]
mod tests;
