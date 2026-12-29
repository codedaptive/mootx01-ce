use crate::provider_description::ProviderDescription;

impl ProviderDescription {
    pub(crate) fn name(&self) -> &'static str {
        match self {
            Self::CoreMl { .. } => "coreml",
            Self::VitisAi { .. } => "vitisai",
            Self::Qnn => "qnn",
            Self::OpenVinoNpu => "openvino",
            Self::DirectMl => "directml",
            Self::Cuda => "cuda",
            Self::MiGraphX => "migraphx",
            Self::Cpu => "cpu",
        }
    }
}

#[cfg(test)]
#[path = "provider_description_name_tests.rs"]
mod tests;
