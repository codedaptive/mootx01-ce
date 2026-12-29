// codechi:test zit
use crate::{ComputeUnit, ListRefusal, ListRefusalClass, NoProviderGap, OnnxRuntimeError, RungError};

#[test]
fn rung_errors_display_their_texts() {
    let rows = [
        (RungError::Gap(NoProviderGap { unit: ComputeUnit::Gpu }), "no gpu provider in this library"),
        (
            RungError::Providers(OnnxRuntimeError::RuntimeNotLoaded),
            "ONNX Runtime is not loaded: call initialize first",
        ),
        (
            RungError::Failed {
                unit: ComputeUnit::NeuralEngine,
                refusals: vec![
                    ListRefusal { list: "vitisai", class: ListRefusalClass::InvalidGraph, error: "graph refused".to_string() },
                    ListRefusal { list: "openvino", class: ListRefusalClass::Other, error: "no NPU device for OpenVINOExecutionProvider".to_string() },
                ],
            },
            "no neural-engine provider list opened the model: vitisai: graph refused; openvino: no NPU device for OpenVINOExecutionProvider",
        ),
    ];
    for (error, expected) in rows {
        assert_eq!(error.to_string(), expected, "{error:?}");
    }
}
