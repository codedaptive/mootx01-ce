use ort::tensor::TensorElementType;
use ort::value::ValueType;

pub(crate) fn onnx_element_type(value: &ValueType) -> Option<TensorElementType> {
    match value {
        ValueType::Tensor { ty, .. } => Some(*ty),
        _ => None,
    }
}
