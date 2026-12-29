mod check_gliclass_graph;
mod load_onnx_gliclass_member;
mod onnx_gliclass_backend_factory;
mod onnx_gliclass_inputs;
mod onnx_gliclass_scorer;

pub use load_onnx_gliclass_member::load_onnx_gliclass_member;
pub use onnx_gliclass_backend_factory::OnnxGliclassBackendFactory;

const INVALID_MEMBER: &str = "invalid GLiClass finder member";
const MEMBER_INPUTS: [&str; 6] =
    ["input_high", "input_mid", "input_low", "attention_mask", "label_pool", "text_mask"];

pub(crate) fn member_inputs(text_features: bool) -> &'static [&'static str] {
    if text_features { &MEMBER_INPUTS } else { &MEMBER_INPUTS[..5] }
}
