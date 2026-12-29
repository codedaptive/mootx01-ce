use super::onnx_graph_description::OnnxGraphDescription;
use super::onnx_tensor_description::OnnxTensorDescription;
use super::onnx_tiny_geometry::OnnxTinyGeometry;
use model_runtime_kit::RuntimeFailure;
use ort::tensor::TensorElementType::{self, Float16, Float32, Int32};

const PREFILL_INPUTS: [&str; 5] = ["input_ids", "attention_mask", "position", "cache_k", "cache_v"];
const DECODE_INPUTS: [&str; 5] = ["input_ids", "attention_mask", "cache_pos", "cache_k", "cache_v"];
const OUTPUTS: [&str; 3] = ["logits", "present_cache_k", "present_cache_v"];

pub(super) fn check_onnx_tiny_geometry(
    prefill: &OnnxGraphDescription,
    decode: &OnnxGraphDescription,
) -> Result<OnnxTinyGeometry, RuntimeFailure> {
    let named = names_are(&prefill.inputs, &PREFILL_INPUTS) && names_are(&decode.inputs, &DECODE_INPUTS)
        && names_are(&prefill.outputs, &OUTPUTS) && names_are(&decode.outputs, &OUTPUTS);
    named.then(|| geometry(prefill, decode)).flatten().ok_or(RuntimeFailure::AssetMismatch)
}

fn geometry(prefill: &OnnxGraphDescription, decode: &OnnxGraphDescription) -> Option<OnnxTinyGeometry> {
    let cache = shape(&prefill.inputs, "cache_k", Float16)?;
    let &[layers, 1, heads, maximum, dimension] = cache else { return None };
    let &[1, length] = shape(&prefill.inputs, "input_ids", Int32)? else { return None };
    let &[1, vocabulary] = shape(&prefill.outputs, "logits", Float32)? else { return None };
    let caches = [prefill, decode].iter().all(|graph| {
        ["cache_k", "cache_v"].iter().all(|name| shape(&graph.inputs, name, Float16) == Some(cache))
            && ["present_cache_k", "present_cache_v"].iter().all(|name| shape(&graph.outputs, name, Float16) == Some(cache))
    });
    let fixed = [
        shape(&prefill.inputs, "attention_mask", Int32) == Some(&[1, length][..]),
        shape(&prefill.inputs, "position", Int32) == Some(&[1][..]),
        shape(&decode.inputs, "input_ids", Int32) == Some(&[1, 1][..]),
        shape(&decode.inputs, "attention_mask", Int32) == Some(&[1, maximum][..]),
        shape(&decode.inputs, "cache_pos", Int32) == Some(&[1][..]),
        shape(&decode.outputs, "logits", Float32) == Some(&[1, vocabulary][..]),
    ];
    let sized = [layers, heads, maximum, dimension, vocabulary, length].iter().all(|&size| size > 0) && length <= maximum;
    (caches && fixed.iter().all(|&held| held) && sized).then_some(())?;
    Some(OnnxTinyGeometry {
        prefill_tokens: usize::try_from(length).ok()?,
        maximum_tokens: usize::try_from(maximum).ok()?,
        layers: usize::try_from(layers).ok()?,
        key_value_heads: usize::try_from(heads).ok()?,
        head_dimension: usize::try_from(dimension).ok()?,
    })
}

fn names_are(tensors: &[OnnxTensorDescription], names: &[&str]) -> bool {
    tensors.len() == names.len() && names.iter().all(|name| tensors.iter().any(|tensor| tensor.name == *name))
}

fn shape<'a>(tensors: &'a [OnnxTensorDescription], name: &str, element: TensorElementType) -> Option<&'a [i64]> {
    tensors.iter().find(|tensor| tensor.name == name && tensor.element == Some(element)).map(|tensor| tensor.shape.as_slice())
}

#[cfg(test)]
#[path = "check_onnx_tiny_geometry_tests.rs"]
mod tests;
