use crate::provider_description::ProviderDescription;

impl ProviderDescription {
    pub(crate) fn win_ml_provider_name(&self) -> Option<&'static str> {
        match self {
            Self::VitisAi { .. } => Some("VitisAIExecutionProvider"),
            Self::Qnn => Some("QNNExecutionProvider"),
            Self::OpenVinoNpu => Some("OpenVINOExecutionProvider"),
            Self::CoreMl { .. } | Self::DirectMl | Self::Cuda | Self::MiGraphX | Self::Cpu => None,
        }
    }
}

#[cfg(test)]
#[path = "win_ml_provider_name_tests.rs"]
mod tests;
