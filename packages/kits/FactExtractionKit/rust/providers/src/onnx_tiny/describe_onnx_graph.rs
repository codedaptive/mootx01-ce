use super::onnx_graph_description::OnnxGraphDescription;
use super::onnx_tensor_description::OnnxTensorDescription;
use ort::session::Session;
use ort::value::ValueType;

pub(super) fn describe_onnx_graph(session: &Session) -> OnnxGraphDescription {
    OnnxGraphDescription {
        inputs: session.inputs.iter().map(|input| describe(&input.name, &input.input_type)).collect(),
        outputs: session.outputs.iter().map(|output| describe(&output.name, &output.output_type)).collect(),
    }
}

fn describe(name: &str, value: &ValueType) -> OnnxTensorDescription {
    OnnxTensorDescription {
        name: name.to_string(),
        element: value.tensor_type(),
        shape: value.tensor_shape().map(|shape| shape.to_vec()).unwrap_or_default(),
    }
}
