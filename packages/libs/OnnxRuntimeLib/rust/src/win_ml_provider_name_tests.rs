// codechi:test zit
use std::collections::BTreeMap;

use crate::core_ml_compute_units::CoreMlComputeUnits;
use crate::provider_description::ProviderDescription;
use crate::win_ml_plugin_providers::WIN_ML_PLUGIN_PROVIDERS;

#[test]
fn only_the_win_ml_plugin_providers_have_a_catalog_name() {
    let rows = [
        (
            ProviderDescription::CoreMl {
                compute_units: CoreMlComputeUnits::CpuAndGpu,
                cache_dir: "/caches/onnx-coreml".to_string(),
            },
            None,
        ),
        (ProviderDescription::VitisAi { options: BTreeMap::new() }, Some("VitisAIExecutionProvider")),
        (ProviderDescription::Qnn, Some("QNNExecutionProvider")),
        (ProviderDescription::OpenVinoNpu, Some("OpenVINOExecutionProvider")),
        (ProviderDescription::DirectMl, None),
        (ProviderDescription::Cuda, None),
        (ProviderDescription::MiGraphX, None),
        (ProviderDescription::Cpu, None),
    ];
    let named: Vec<&str> = rows.iter().filter_map(|(description, _)| description.win_ml_provider_name()).collect();
    for (description, expected) in &rows {
        assert_eq!(description.win_ml_provider_name(), *expected, "{description:?}");
    }
    assert_eq!(named, WIN_ML_PLUGIN_PROVIDERS);
}
