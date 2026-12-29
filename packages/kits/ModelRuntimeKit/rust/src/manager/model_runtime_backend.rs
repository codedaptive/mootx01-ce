use std::sync::atomic::AtomicBool;
use crate::RuntimeFailure;
use super::{ClassificationRequest, RuntimeClassification, RuntimeGeneration, RuntimeMemorySample, StructuredGenerationRequest};

/// Inference backend for one loaded package. The manager guards it with a Mutex, so one request runs on it at a time.
/// `unload` is called only when no request is running on the backend.
pub trait ModelRuntimeBackend: Send {
    /// Runs one classification. `cancelled` is set by `cancel`, or when the owning lease is released.
    /// The manager checks the returned request ID, covered-label count and scores, and reports a mismatch as InferenceFailed.
    fn classify(&mut self, request:&ClassificationRequest, cancelled:&AtomicBool)->Result<RuntimeClassification,RuntimeFailure>;
    /// Runs one structured generation. `cancelled` is set as for `classify`.
    /// The manager reports output with more tokens than `maximum_output_tokens` as InferenceFailed.
    fn generate(&mut self, request:&StructuredGenerationRequest, cancelled:&AtomicBool)->Result<RuntimeGeneration,RuntimeFailure>;
    /// Reports resident and worker memory in bytes. `now_millis` is the time `status` was called with.
    /// `status` skips a backend with a running call (busy or locked). The sampler must return promptly and never wait on inference.
    /// A sample with both byte counts None counts the backend as unobserved.
    fn observed_memory(&self, now_millis:i64)->RuntimeMemorySample;
    /// Releases the model's memory. Called with no request running on the backend.
    /// When the manager unloads an idle backend, the package stays charged until this returns.
    fn unload(&mut self);
}
