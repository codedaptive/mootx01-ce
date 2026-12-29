// codechi:test zit
use std::collections::BTreeMap;

use super::carried_provider;
use crate::core_ml_compute_units::CoreMlComputeUnits;
use crate::provider_description::ProviderDescription;

#[test]
fn each_description_asks_about_its_ort_provider_name() {
    let rows = [
        (
            ProviderDescription::CoreMl {
                compute_units: CoreMlComputeUnits::CpuAndNeuralEngine,
                cache_dir: "/caches/onnx-coreml".to_string(),
            },
            "CoreMLExecutionProvider",
        ),
        (ProviderDescription::VitisAi { options: BTreeMap::new() }, "VitisAIExecutionProvider"),
        (ProviderDescription::Qnn, "QNNExecutionProvider"),
        (ProviderDescription::OpenVinoNpu, "OpenVINOExecutionProvider"),
        (ProviderDescription::DirectMl, "DmlExecutionProvider"),
        (ProviderDescription::Cuda, "CUDAExecutionProvider"),
        (ProviderDescription::MiGraphX, "MIGraphXExecutionProvider"),
        (ProviderDescription::Cpu, "CPUExecutionProvider"),
    ];
    for (description, expected) in rows {
        assert_eq!(carried_provider(&description).name(), expected, "{description:?}");
    }
}
