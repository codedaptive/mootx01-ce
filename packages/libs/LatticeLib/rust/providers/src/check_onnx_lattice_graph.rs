use model_runtime_kit::RuntimeFailure;
use ort::tensor::TensorElementType;

use crate::lattice_classifier_shape::LatticeClassifierShape;

pub(crate) const ONNX_LATTICE_INPUTS: [&str; 5] = ["input_high", "input_mid", "input_low", "attention_mask", "label_pool"];

pub(crate) fn check_onnx_lattice_graph(
    inputs: &[(String, Option<TensorElementType>, Vec<i64>)],
    outputs: &[(String, Option<TensorElementType>, Vec<i64>)],
    shape: LatticeClassifierShape,
) -> Result<(), RuntimeFailure> {
    let (length, capacity) = (shape.sequence_length, shape.label_capacity);
    let sizes = |dims: &[i64]| dims.iter().map(|&dim| usize::try_from(dim).ok()).collect::<Option<Vec<usize>>>();
    let inputs_match = inputs.len() == ONNX_LATTICE_INPUTS.len()
        && ONNX_LATTICE_INPUTS.iter().all(|name| {
            let expected = if *name == "label_pool" { vec![1, capacity, length] } else { vec![1, length] };
            inputs.iter().any(|(given, ty, dims)| {
                given == name && *ty == Some(TensorElementType::Float16) && sizes(dims).as_ref() == Some(&expected)
            })
        });
    let logits_match = matches!(outputs, [(name, ty, dims)]
        if name == "logits"
            && *ty == Some(TensorElementType::Float16)
            && matches!(sizes(dims).as_deref(), Some(&[1, width]) if width >= capacity));
    if inputs_match && logits_match {
        Ok(())
    } else {
        Err(RuntimeFailure::AssetMismatch)
    }
}

#[cfg(test)]
#[path = "check_onnx_lattice_graph_tests.rs"]
mod tests;
