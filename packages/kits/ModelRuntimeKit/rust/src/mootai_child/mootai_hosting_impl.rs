use std::collections::BTreeSet;
use std::ffi::OsString;
use crate::ModelComputeUnit;
use super::MootAIHosting;

impl MootAIHosting {
    /// Whether nothing is hosted.
    pub fn is_empty(&self) -> bool {
        self.span_encoder.is_none() && self.pair_scorer.is_none() && self.worker_arguments.is_none()
    }

    pub fn arguments(&self, gpu_first: &BTreeSet<String>, start_unit: Option<ModelComputeUnit>) -> Vec<OsString> {
        let mut arguments: Vec<OsString> = Vec::new();
        if let Some(directory) = &self.span_encoder {
            arguments.extend(["--span-encoder".into(), directory.clone().into_os_string()]);
        }
        if let Some(directory) = &self.pair_scorer {
            arguments.extend(["--pair-scorer".into(), directory.clone().into_os_string()]);
        }
        for model in gpu_first { arguments.extend(["--gpu-first".into(), model.into()]); }
        if let Some(unit) = start_unit { arguments.extend(["--start-unit".into(), unit.as_str().into()]); }
        if let Some(worker_arguments) = &self.worker_arguments {
            arguments.push("--".into());
            arguments.extend(worker_arguments.iter().cloned());
        }
        arguments
    }
}
