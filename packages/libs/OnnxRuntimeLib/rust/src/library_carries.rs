use ort::execution_providers::coreml::CoreMLExecutionProvider;
use ort::execution_providers::{
    CPUExecutionProvider, CUDAExecutionProvider, DirectMLExecutionProvider, ExecutionProvider,
    MIGraphXExecutionProvider, OpenVINOExecutionProvider, QNNExecutionProvider, VitisAIExecutionProvider,
};

use crate::ort_status::ort_status;
use crate::provider_description::ProviderDescription;
use crate::OnnxRuntimeError;

pub(crate) fn library_carries(description: &ProviderDescription) -> Result<bool, OnnxRuntimeError> {
    carried_provider(description).is_available().map_err(ort_status)
}

fn carried_provider(description: &ProviderDescription) -> Box<dyn ExecutionProvider> {
    match description {
        ProviderDescription::CoreMl { .. } => Box::new(CoreMLExecutionProvider::default()),
        ProviderDescription::VitisAi { .. } => Box::new(VitisAIExecutionProvider::default()),
        ProviderDescription::Qnn => Box::new(QNNExecutionProvider::default()),
        ProviderDescription::OpenVinoNpu => Box::new(OpenVINOExecutionProvider::default()),
        ProviderDescription::DirectMl => Box::new(DirectMLExecutionProvider::default()),
        ProviderDescription::Cuda => Box::new(CUDAExecutionProvider::default()),
        ProviderDescription::MiGraphX => Box::new(MIGraphXExecutionProvider::default()),
        ProviderDescription::Cpu => Box::new(CPUExecutionProvider::default()),
    }
}

#[cfg(test)]
#[path = "library_carries_tests.rs"]
mod tests;
