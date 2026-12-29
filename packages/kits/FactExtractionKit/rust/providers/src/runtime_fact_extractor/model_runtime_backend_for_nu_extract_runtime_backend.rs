use std::sync::atomic::AtomicBool;
use model_runtime_kit::{ClassificationRequest,ModelRuntimeBackend,RuntimeClassification,RuntimeFailure,RuntimeGeneration,
    RuntimeMemorySample,StructuredGenerationRequest};

use super::nu_extract_runtime_backend::NuExtractRuntimeBackend;

impl ModelRuntimeBackend for NuExtractRuntimeBackend {
    fn classify(&mut self,_:&ClassificationRequest,_:&AtomicBool)->Result<RuntimeClassification,RuntimeFailure> {
        Err(RuntimeFailure::UnsupportedPackage)
    }
    fn generate(&mut self,request:&StructuredGenerationRequest,cancelled:&AtomicBool)
        ->Result<RuntimeGeneration,RuntimeFailure> {
        if let Some(refusal)=&self.refusal {return Err(refusal.clone());}
        let generation=self.generate_once(request,cancelled)?;
        self.verify_after_load()?;
        Ok(generation)
    }
    /// Samples the worker's bytes through `MootAINuExtractClient::resident_bytes`.
    /// That read returns promptly: it never awaits inference or the child's
    /// lifecycle. The returned `RuntimeMemorySample` is always present; its
    /// `worker_bytes` is `None` when the sample cannot be taken without waiting.
    /// This backend reports no resident bytes of its own (`resident_bytes` is `None`).
    fn observed_memory(&self,now:i64)->RuntimeMemorySample {
        RuntimeMemorySample {resident_bytes:None,worker_bytes:self.host.worker_bytes(),sampled_at_millis:now}
    }
    fn unload(&mut self) {
        self.host.shutdown();
    }
}
