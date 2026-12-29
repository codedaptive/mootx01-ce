use super::onnx_tensor_description::OnnxTensorDescription;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct OnnxGraphDescription {
    pub(super) inputs: Vec<OnnxTensorDescription>,
    pub(super) outputs: Vec<OnnxTensorDescription>,
}
