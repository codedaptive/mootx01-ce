// codechi:test zit
use std::collections::BTreeMap;

use super::dispatch_provider;
use crate::core_ml_compute_units::CoreMlComputeUnits;
use crate::provider_description::ProviderDescription;

#[test]
fn each_description_builds_its_provider_with_error_on_failure() {
    let rows = [
        (
            ProviderDescription::CoreMl {
                compute_units: CoreMlComputeUnits::CpuAndNeuralEngine,
                cache_dir: "/caches/onnx-coreml".to_string(),
            },
            "CoreMLExecutionProvider { error_on_failure: true }",
        ),
        (
            ProviderDescription::VitisAi {
                options: BTreeMap::from([("config_file".to_string(), "/tmp/vaip_config.json".to_string())]),
            },
            "VitisAIExecutionProvider { error_on_failure: true }",
        ),
        (ProviderDescription::Qnn, "QNNExecutionProvider { error_on_failure: true }"),
        (ProviderDescription::OpenVinoNpu, "OpenVINOExecutionProvider { error_on_failure: true }"),
        (ProviderDescription::DirectMl, "DmlExecutionProvider { error_on_failure: true }"),
        (ProviderDescription::Cuda, "CUDAExecutionProvider { error_on_failure: true }"),
        (ProviderDescription::MiGraphX, "MIGraphXExecutionProvider { error_on_failure: true }"),
        (ProviderDescription::Cpu, "CPUExecutionProvider { error_on_failure: true }"),
    ];
    for (description, expected) in rows {
        assert_eq!(format!("{:?}", dispatch_provider(&description)), expected);
    }
}
