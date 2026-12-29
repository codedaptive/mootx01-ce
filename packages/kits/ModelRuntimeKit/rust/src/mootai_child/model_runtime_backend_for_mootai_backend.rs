use std::sync::atomic::AtomicBool;
use crate::{ClassificationRequest, ModelRuntimeBackend, RuntimeClassification, RuntimeFailure, RuntimeGeneration,
    RuntimeMemorySample, StructuredGenerationRequest};
use super::MootAIBackend;

impl ModelRuntimeBackend for MootAIBackend {
    fn classify(&mut self, request: &ClassificationRequest, cancelled: &AtomicBool) -> Result<RuntimeClassification, RuntimeFailure> {
        self.child.classify(&self.package_id, request, cancelled).map_err(|failure| failure.runtime_failure())
    }

    fn generate(&mut self, request: &StructuredGenerationRequest, cancelled: &AtomicBool) -> Result<RuntimeGeneration, RuntimeFailure> {
        self.child.generate(&self.package_id, request, cancelled).map_err(|failure| failure.runtime_failure())
    }

    /// The child's memory, reported by one backend only
    /// (`MootAIChild::resident_bytes`). Returns promptly and never waits on a
    /// lock: a sample taken while the child is busy launching or stopping
    /// carries `None` (S-173).
    fn observed_memory(&self, now_millis: i64) -> RuntimeMemorySample {
        RuntimeMemorySample { resident_bytes: None, worker_bytes: self.child.resident_bytes(&self.package_id),
            sampled_at_millis: now_millis }
    }

    /// Unload the package in the child.
    fn unload(&mut self) { self.child.unload(&self.package_id); }
}
