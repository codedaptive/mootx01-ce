use ort::tensor::TensorElementType;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct OnnxTensorDescription {
    pub(super) name: String,
    pub(super) element: Option<TensorElementType>,
    pub(super) shape: Vec<i64>,
}
