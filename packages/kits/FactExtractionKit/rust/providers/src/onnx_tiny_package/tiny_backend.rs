use std::sync::atomic::AtomicBool;

use model_runtime_kit::{ClassificationRequest, ModelRuntimeBackend, RuntimeClassification, RuntimeFailure,
    RuntimeGeneration, RuntimeMemorySample, StructuredGenerationRequest};

use crate::onnx_tiny::OnnxTinyEngine;

pub(crate) struct TinyBackend(pub(crate) Option<OnnxTinyEngine>);

impl ModelRuntimeBackend for TinyBackend {
    fn classify(&mut self, _: &ClassificationRequest, _: &AtomicBool) -> Result<RuntimeClassification, RuntimeFailure> {
        Err(RuntimeFailure::UnsupportedPackage)
    }

    fn generate(&mut self, _: &StructuredGenerationRequest, _: &AtomicBool) -> Result<RuntimeGeneration, RuntimeFailure> {
        Err(RuntimeFailure::UnsupportedPackage)
    }

    fn observed_memory(&self, now_millis: i64) -> RuntimeMemorySample {
        RuntimeMemorySample { resident_bytes: None, worker_bytes: None, sampled_at_millis: now_millis }
    }

    fn unload(&mut self) {
        self.0 = None;
    }
}
