use ort::tensor::TensorElementType::{self, Float16, Float32};

pub(crate) fn check_onnx_signature(
    inputs: &[(&str, Option<TensorElementType>)],
    outputs: &[(&str, Option<TensorElementType>)],
    expected_inputs: &[&str],
    output: &str,
) -> bool {
    let inputs_match = inputs.len() == expected_inputs.len()
        && expected_inputs.iter().all(|&name| inputs.contains(&(name, Some(Float16))));
    inputs_match && outputs.iter().any(|&(name, ty)| name == output && matches!(ty, Some(Float16 | Float32)))
}

#[cfg(test)]
#[path = "check_onnx_signature_tests.rs"]
mod tests;
