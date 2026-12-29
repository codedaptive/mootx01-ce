use ort::execution_providers::coreml::CoreMLExecutionProvider;
use ort::execution_providers::{
    ArbitrarilyConfigurableExecutionProvider, CPUExecutionProvider, CUDAExecutionProvider,
    DirectMLExecutionProvider, ExecutionProviderDispatch, MIGraphXExecutionProvider, OpenVINOExecutionProvider,
    QNNExecutionProvider, VitisAIExecutionProvider,
};

use crate::provider_description::ProviderDescription;
use crate::provider_options::provider_options;

pub(crate) fn dispatch_provider(description: &ProviderDescription) -> ExecutionProviderDispatch {
    let dispatch = match description {
        ProviderDescription::CoreMl { .. } => configured(CoreMLExecutionProvider::default(), description).build(),
        ProviderDescription::VitisAi { .. } => configured(VitisAIExecutionProvider::default(), description).build(),
        ProviderDescription::OpenVinoNpu => configured(OpenVINOExecutionProvider::default(), description).build(),
        ProviderDescription::Qnn => QNNExecutionProvider::default().build(),
        ProviderDescription::DirectMl => DirectMLExecutionProvider::default().build(),
        ProviderDescription::Cuda => CUDAExecutionProvider::default().build(),
        ProviderDescription::MiGraphX => MIGraphXExecutionProvider::default().build(),
        ProviderDescription::Cpu => CPUExecutionProvider::default().build(),
    };
    dispatch.error_on_failure()
}

fn configured<P: ArbitrarilyConfigurableExecutionProvider>(provider: P, description: &ProviderDescription) -> P {
    provider_options(description)
        .into_iter()
        .fold(provider, |provider, (key, value)| provider.with_arbitrary_config(key, value))
}

#[cfg(test)]
#[path = "dispatch_provider_tests.rs"]
mod tests;
