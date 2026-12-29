// codechi:test zut
use crate::rung_failure_on::rung_failure_on;

#[cfg(target_os = "macos")]
#[test]
fn public_wrapper_refuses_coreml_contention_on_macos() {
    use crate::rung_error_to_rung_failure;
    use model_runtime_kit::{ModelComputeUnit, RungFailure};
    use onnx_runtime_lib::{ComputeUnit, ListRefusal, ListRefusalClass, RungError};

    assert_eq!(
        rung_error_to_rung_failure(
            ModelComputeUnit::NeuralEngine,
            RungError::Failed {
                unit: ComputeUnit::NeuralEngine,
                refusals: vec![ListRefusal {
                    list: "coreml",
                    class: ListRefusalClass::Other,
                    error: "Failed to create MLModel while building the execution plan".to_string(),
                }],
            },
            None,
            std::path::Path::new("unused.onnx"),
        ),
        RungFailure::Refused("Failed to create MLModel while building the execution plan".to_string()),
    );
}

#[cfg(not(target_os = "macos"))]
#[test]
fn public_wrapper_fails_coreml_contention_on_other_platforms() {
    use crate::rung_error_to_rung_failure;
    use model_runtime_kit::{ModelComputeUnit, RungFailure};
    use onnx_runtime_lib::{ComputeUnit, ListRefusal, ListRefusalClass, RungError};

    assert_eq!(
        rung_error_to_rung_failure(
            ModelComputeUnit::NeuralEngine,
            RungError::Failed {
                unit: ComputeUnit::NeuralEngine,
                refusals: vec![ListRefusal {
                    list: "coreml",
                    class: ListRefusalClass::Other,
                    error: "Failed to create MLModel while building the execution plan".to_string(),
                }],
            },
            None,
            std::path::Path::new("unused.onnx"),
        ),
        RungFailure::Failed("no neural-engine provider list opened the model: coreml: Failed to create MLModel while building the execution plan".to_string()),
    );
}

#[test]
fn a_rung_error_becomes_the_walks_rung_failure() {
    use model_runtime_kit::{ModelComputeUnit, RungFailure};
    use onnx_runtime_lib::{ComputeUnit, ListRefusal, ListRefusalClass, NoProviderGap, OnnxRuntimeError, RungError};
    use ListRefusalClass::{InvalidGraph, InvalidProtobuf, NoSuchFile, Other};
    let contention = "Failed to create MLModel while building the execution plan";
    let failed = |unit, refusals: &[(&'static str, ListRefusalClass, &str)]| RungError::Failed { unit,
        refusals: refusals.iter().map(|&(list, class, error)| ListRefusal { list, class, error: error.to_string() }).collect() };
    for (name, unit, error, engine_is_coreml, expected) in [
        ("gap", ModelComputeUnit::Gpu, RungError::Gap(NoProviderGap { unit: ComputeUnit::Gpu }), true,
         RungFailure::Absent("no gpu provider in this library".to_string())),
        ("engine contention on macOS", ModelComputeUnit::NeuralEngine, failed(ComputeUnit::NeuralEngine, &[("coreml", Other, contention)]), true,
         RungFailure::Refused(contention.to_string())),
        ("engine contention on Windows and Linux", ModelComputeUnit::NeuralEngine, failed(ComputeUnit::NeuralEngine, &[("coreml", Other, contention)]), false,
         RungFailure::Failed("no neural-engine provider list opened the model: coreml: Failed to create MLModel while building the execution plan".to_string())),
        ("engine error that is not contention fails", ModelComputeUnit::NeuralEngine, failed(ComputeUnit::NeuralEngine, &[("coreml", Other, "boom")]), true,
         RungFailure::Failed("no neural-engine provider list opened the model: coreml: boom".to_string())),
        ("gpu contention", ModelComputeUnit::Gpu, failed(ComputeUnit::Gpu, &[("coreml", Other, contention)]), true,
         RungFailure::Failed(format!("no gpu provider list opened the model: coreml: {contention}"))),
        ("two refusals", ModelComputeUnit::Gpu, failed(ComputeUnit::Gpu, &[("coreml", Other, "boom"), ("webgpu", Other, "bang")]), true,
         RungFailure::Failed("no gpu provider list opened the model: coreml: boom; webgpu: bang".to_string())),
        ("no such file", ModelComputeUnit::Cpu, failed(ComputeUnit::Cpu, &[("cpu", NoSuchFile, "no file")]), true,
         RungFailure::Asset("no cpu provider list opened the model: cpu: no file".to_string())),
        ("invalid protobuf", ModelComputeUnit::Cpu, failed(ComputeUnit::Cpu, &[("cpu", InvalidProtobuf, "bad proto")]), true,
         RungFailure::Asset("no cpu provider list opened the model: cpu: bad proto".to_string())),
        ("invalid graph", ModelComputeUnit::Gpu, failed(ComputeUnit::Gpu, &[("webgpu", InvalidGraph, "bad graph")]), true,
         RungFailure::Asset("no gpu provider list opened the model: webgpu: bad graph".to_string())),
        ("an asset refusal beside another", ModelComputeUnit::Gpu, failed(ComputeUnit::Gpu, &[("coreml", InvalidGraph, "bad graph"), ("webgpu", Other, "bang")]), true,
         RungFailure::Asset("no gpu provider list opened the model: coreml: bad graph; webgpu: bang".to_string())),
        ("no refusals", ModelComputeUnit::Cpu, failed(ComputeUnit::Cpu, &[]), true,
         RungFailure::Failed("no cpu provider list opened the model: ".to_string())),
        ("providers", ModelComputeUnit::Cpu, RungError::Providers(OnnxRuntimeError::RuntimeNotLoaded), true,
         RungFailure::Absent("ONNX Runtime is not loaded: call initialize first".to_string())),
    ] {
        assert_eq!(rung_failure_on(unit, error, engine_is_coreml), expected, "{name}");
    }
}
