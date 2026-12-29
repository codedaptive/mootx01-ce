// codechi:test zit
use std::collections::BTreeMap;

use super::describe_provider_lists;
use crate::core_ml_compute_units::CoreMlComputeUnits;
use crate::provider_description::ProviderDescription;
use crate::provider_platform::ProviderPlatform;
use crate::{ComputeUnit, OnnxRuntimeError};

#[test]
fn each_platform_and_unit_has_the_spec_lists() {
    let cache = "/caches/onnx-coreml";
    let no_options = BTreeMap::new();
    let vitis = || ProviderDescription::VitisAi { options: BTreeMap::new() };
    let rows = [
        (
            ProviderPlatform::MacOs,
            ComputeUnit::NeuralEngine,
            vec![ProviderDescription::CoreMl {
                compute_units: CoreMlComputeUnits::CpuAndNeuralEngine,
                cache_dir: "/caches/onnx-coreml".to_string(),
            }],
        ),
        (
            ProviderPlatform::MacOs,
            ComputeUnit::Gpu,
            vec![ProviderDescription::CoreMl {
                compute_units: CoreMlComputeUnits::CpuAndGpu,
                cache_dir: "/caches/onnx-coreml".to_string(),
            }],
        ),
        (ProviderPlatform::MacOs, ComputeUnit::Cpu, vec![ProviderDescription::Cpu]),
        (
            ProviderPlatform::Windows,
            ComputeUnit::NeuralEngine,
            vec![vitis(), ProviderDescription::Qnn, ProviderDescription::OpenVinoNpu],
        ),
        (ProviderPlatform::Windows, ComputeUnit::Gpu, vec![ProviderDescription::DirectMl]),
        (ProviderPlatform::Windows, ComputeUnit::Cpu, vec![ProviderDescription::Cpu]),
        (ProviderPlatform::Linux, ComputeUnit::NeuralEngine, vec![vitis(), ProviderDescription::OpenVinoNpu]),
        (ProviderPlatform::Linux, ComputeUnit::Gpu, vec![ProviderDescription::Cuda, ProviderDescription::MiGraphX]),
        (ProviderPlatform::Linux, ComputeUnit::Cpu, vec![ProviderDescription::Cpu]),
    ];
    for (platform, unit, expected) in rows {
        assert_eq!(describe_provider_lists(platform, unit, Some(cache), &no_options), Ok(expected), "{platform:?} {unit:?}");
    }
    let without_cache = [
        (ProviderPlatform::MacOs, ComputeUnit::Cpu, Ok(vec![ProviderDescription::Cpu])),
        (ProviderPlatform::Windows, ComputeUnit::Cpu, Ok(vec![ProviderDescription::Cpu])),
        (ProviderPlatform::Linux, ComputeUnit::Cpu, Ok(vec![ProviderDescription::Cpu])),
        (ProviderPlatform::MacOs, ComputeUnit::NeuralEngine, Err(OnnxRuntimeError::CacheDirRequired { unit: ComputeUnit::NeuralEngine })),
        (ProviderPlatform::MacOs, ComputeUnit::Gpu, Err(OnnxRuntimeError::CacheDirRequired { unit: ComputeUnit::Gpu })),
        (ProviderPlatform::Windows, ComputeUnit::NeuralEngine, Err(OnnxRuntimeError::CacheDirRequired { unit: ComputeUnit::NeuralEngine })),
        (ProviderPlatform::Windows, ComputeUnit::Gpu, Err(OnnxRuntimeError::CacheDirRequired { unit: ComputeUnit::Gpu })),
        (ProviderPlatform::Linux, ComputeUnit::NeuralEngine, Err(OnnxRuntimeError::CacheDirRequired { unit: ComputeUnit::NeuralEngine })),
        (ProviderPlatform::Linux, ComputeUnit::Gpu, Err(OnnxRuntimeError::CacheDirRequired { unit: ComputeUnit::Gpu })),
    ];
    for (platform, unit, expected) in without_cache {
        assert_eq!(describe_provider_lists(platform, unit, None, &no_options), expected, "{platform:?} {unit:?} no cache");
    }
}

#[test]
fn vitisai_options_reach_only_the_vitisai_lists() {
    let cache = "/caches/onnx-coreml";
    let options = BTreeMap::from([
        ("config_file".to_string(), "/tmp/vaip_config.json".to_string()),
        ("graph_split_export_tensor_names".to_string(), "/LayerNormalization_24_output_0".to_string()),
    ]);
    let with_options = || ProviderDescription::VitisAi {
        options: BTreeMap::from([
            ("config_file".to_string(), "/tmp/vaip_config.json".to_string()),
            ("graph_split_export_tensor_names".to_string(), "/LayerNormalization_24_output_0".to_string()),
        ]),
    };
    assert_eq!(
        describe_provider_lists(ProviderPlatform::Windows, ComputeUnit::NeuralEngine, Some(cache), &options),
        Ok(vec![with_options(), ProviderDescription::Qnn, ProviderDescription::OpenVinoNpu])
    );
    assert_eq!(
        describe_provider_lists(ProviderPlatform::Linux, ComputeUnit::NeuralEngine, Some(cache), &options),
        Ok(vec![with_options(), ProviderDescription::OpenVinoNpu])
    );
    let unchanged = [
        (ProviderPlatform::MacOs, ComputeUnit::NeuralEngine),
        (ProviderPlatform::MacOs, ComputeUnit::Gpu),
        (ProviderPlatform::MacOs, ComputeUnit::Cpu),
        (ProviderPlatform::Windows, ComputeUnit::Gpu),
        (ProviderPlatform::Windows, ComputeUnit::Cpu),
        (ProviderPlatform::Linux, ComputeUnit::Gpu),
        (ProviderPlatform::Linux, ComputeUnit::Cpu),
    ];
    for (platform, unit) in unchanged {
        assert_eq!(
            describe_provider_lists(platform, unit, Some(cache), &options),
            describe_provider_lists(platform, unit, Some(cache), &BTreeMap::new()),
            "{platform:?} {unit:?}"
        );
    }
}
