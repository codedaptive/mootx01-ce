use std::collections::BTreeMap;

use crate::core_ml_compute_units::CoreMlComputeUnits;
use crate::provider_description::ProviderDescription;
use crate::provider_platform::ProviderPlatform;
use crate::{ComputeUnit, OnnxRuntimeError};

pub(crate) fn describe_provider_lists(
    platform: ProviderPlatform,
    unit: ComputeUnit,
    cache_dir: Option<&str>,
    vitisai_options: &BTreeMap<String, String>,
) -> Result<Vec<ProviderDescription>, OnnxRuntimeError> {
    let core_ml = |compute_units, dir: &str| ProviderDescription::CoreMl { compute_units, cache_dir: dir.to_string() };
    let vitis_ai = || ProviderDescription::VitisAi { options: vitisai_options.clone() };
    match (platform, unit, cache_dir) {
        (_, ComputeUnit::Cpu, _) => Ok(vec![ProviderDescription::Cpu]),
        (_, _, None) => Err(OnnxRuntimeError::CacheDirRequired { unit }),
        (ProviderPlatform::MacOs, ComputeUnit::NeuralEngine, Some(dir)) => {
            Ok(vec![core_ml(CoreMlComputeUnits::CpuAndNeuralEngine, dir)])
        }
        (ProviderPlatform::MacOs, ComputeUnit::Gpu, Some(dir)) => Ok(vec![core_ml(CoreMlComputeUnits::CpuAndGpu, dir)]),
        (ProviderPlatform::Windows, ComputeUnit::NeuralEngine, _) => {
            Ok(vec![vitis_ai(), ProviderDescription::Qnn, ProviderDescription::OpenVinoNpu])
        }
        (ProviderPlatform::Windows, ComputeUnit::Gpu, _) => Ok(vec![ProviderDescription::DirectMl]),
        (ProviderPlatform::Linux, ComputeUnit::NeuralEngine, _) => Ok(vec![vitis_ai(), ProviderDescription::OpenVinoNpu]),
        (ProviderPlatform::Linux, ComputeUnit::Gpu, _) => Ok(vec![ProviderDescription::Cuda, ProviderDescription::MiGraphX]),
    }
}

#[cfg(test)]
#[path = "describe_provider_lists_tests.rs"]
mod tests;
