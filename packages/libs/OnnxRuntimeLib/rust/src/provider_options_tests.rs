// codechi:test zit
use std::collections::BTreeMap;

use super::provider_options;
use crate::core_ml_compute_units::CoreMlComputeUnits;
use crate::provider_description::ProviderDescription;

#[test]
fn each_description_carries_the_spec_provider_options() {
    let rows: [(&str, ProviderDescription, Vec<(&str, &str)>); 5] = [
        (
            "core ml on the neural engine",
            ProviderDescription::CoreMl {
                compute_units: CoreMlComputeUnits::CpuAndNeuralEngine,
                cache_dir: "/caches/onnx-coreml".to_string(),
            },
            vec![
                ("ModelFormat", "MLProgram"),
                ("MLComputeUnits", "CPUAndNeuralEngine"),
                ("RequireStaticInputShapes", "1"),
                ("ModelCacheDirectory", "/caches/onnx-coreml"),
            ],
        ),
        (
            "core ml on the gpu",
            ProviderDescription::CoreMl {
                compute_units: CoreMlComputeUnits::CpuAndGpu,
                cache_dir: "/caches/modèles".to_string(),
            },
            vec![
                ("ModelFormat", "MLProgram"),
                ("MLComputeUnits", "CPUAndGPU"),
                ("RequireStaticInputShapes", "1"),
                ("ModelCacheDirectory", "/caches/modèles"),
            ],
        ),
        (
            "vitisai with a config file",
            ProviderDescription::VitisAi {
                options: BTreeMap::from([
                    ("config_file".to_string(), "/tmp/vaip_config.json".to_string()),
                    ("cache_dir".to_string(), "/tmp/vaip_cache".to_string()),
                ]),
            },
            vec![("cache_dir", "/tmp/vaip_cache"), ("config_file", "/tmp/vaip_config.json")],
        ),
        ("openvino on the npu", ProviderDescription::OpenVinoNpu, vec![("device_type", "NPU")]),
        ("cuda", ProviderDescription::Cuda, vec![]),
    ];
    for (label, description, expected) in rows {
        let expected: Vec<(String, String)> =
            expected.into_iter().map(|(key, value)| (key.to_string(), value.to_string())).collect();
        assert_eq!(provider_options(&description), expected, "{label}");
    }
}
