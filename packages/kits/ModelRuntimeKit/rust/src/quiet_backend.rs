use std::sync::atomic::AtomicBool;
use crate::{ClassificationRequest, ModelRuntimeBackend, RuntimeClassification, RuntimeFailure, RuntimeGeneration,
    RuntimeMemorySample, StructuredGenerationRequest};

pub(crate) struct Quiet;

impl ModelRuntimeBackend for Quiet {
    fn classify(&mut self, _: &ClassificationRequest, _: &AtomicBool) -> Result<RuntimeClassification, RuntimeFailure> {
        Err(RuntimeFailure::UnsupportedPackage)
    }
    fn generate(&mut self, _: &StructuredGenerationRequest, _: &AtomicBool) -> Result<RuntimeGeneration, RuntimeFailure> {
        Err(RuntimeFailure::UnsupportedPackage)
    }
    fn observed_memory(&self, now_millis: i64) -> RuntimeMemorySample {
        RuntimeMemorySample { resident_bytes: None, worker_bytes: None, sampled_at_millis: now_millis }
    }
    fn unload(&mut self) {}
}
