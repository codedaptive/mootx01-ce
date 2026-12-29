// codechi:test zit
use std::collections::BTreeMap;

use crate::core_ml_compute_units::CoreMlComputeUnits;
use crate::provider_description::ProviderDescription;

#[test]
fn each_description_has_its_label() {
    let rows = [
        (
            ProviderDescription::CoreMl {
                compute_units: CoreMlComputeUnits::CpuAndNeuralEngine,
                cache_dir: "/caches/onnx-coreml".to_string(),
            },
            "coreml",
        ),
        (ProviderDescription::VitisAi { options: BTreeMap::new() }, "vitisai"),
        (ProviderDescription::Qnn, "qnn"),
        (ProviderDescription::OpenVinoNpu, "openvino"),
        (ProviderDescription::DirectMl, "directml"),
        (ProviderDescription::Cuda, "cuda"),
        (ProviderDescription::MiGraphX, "migraphx"),
        (ProviderDescription::Cpu, "cpu"),
    ];
    for (description, expected) in rows {
        assert_eq!(description.name(), expected, "{description:?}");
    }
}
