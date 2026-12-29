use crate::core_ml_compute_units::CoreMlComputeUnits;
use crate::provider_description::ProviderDescription;

pub(crate) fn provider_options(description: &ProviderDescription) -> Vec<(String, String)> {
    match description {
        ProviderDescription::CoreMl { compute_units, cache_dir } => {
            let units = match compute_units {
                CoreMlComputeUnits::CpuAndNeuralEngine => "CPUAndNeuralEngine",
                CoreMlComputeUnits::CpuAndGpu => "CPUAndGPU",
            };
            vec![
                ("ModelFormat".to_string(), "MLProgram".to_string()),
                ("MLComputeUnits".to_string(), units.to_string()),
                ("RequireStaticInputShapes".to_string(), "1".to_string()),
                ("ModelCacheDirectory".to_string(), cache_dir.clone()),
            ]
        }
        ProviderDescription::VitisAi { options } => options.iter().map(|(key, value)| (key.clone(), value.clone())).collect(),
        ProviderDescription::OpenVinoNpu => vec![("device_type".to_string(), "NPU".to_string())],
        ProviderDescription::Qnn
        | ProviderDescription::DirectMl
        | ProviderDescription::Cuda
        | ProviderDescription::MiGraphX
        | ProviderDescription::Cpu => Vec::new(),
    }
}

#[cfg(test)]
#[path = "provider_options_tests.rs"]
mod tests;
