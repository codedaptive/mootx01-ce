use std::sync::atomic::{AtomicBool,Ordering};
use fact_extraction_kit::{FactExtractionError,FactExtractionRequest};
use model_runtime_kit::{ModelPackageDescriptor,RuntimeFailure,RuntimeGeneration,StructuredGenerationRequest};

use super::nu_extract_host::NuExtractHost;
use super::raw_template_wire::{RawTemplateEnvelopeOwned,RawTemplateOutput};

pub(super) struct NuExtractRuntimeBackend {
    pub(super) host:NuExtractHost,
    pub(super) descriptor:ModelPackageDescriptor,
    /// The host's engine-load count when the package's files were last verified.
    pub(super) verified_launches:u64,
    /// The refusal the check after a load found; every later request returns it.
    pub(super) refusal:Option<RuntimeFailure>,
}
impl NuExtractRuntimeBackend {
    /// After a generation in which a child loaded the engine afresh, verify
    /// the descriptor's identity and the package's files against it: the
    /// manager checked them before its load, and this is the check after the
    /// child actually read them. An identity failure refuses as
    /// UnsupportedPackage, a file difference as AssetMismatch. Either stops the
    /// host, and this and every later request fails with that same refusal.
    pub(super) fn verify_after_load(&mut self)->Result<(),RuntimeFailure> {
        let launches=self.host.launches();
        if launches==self.verified_launches {return Ok(());}
        if let Err(failure)=self.descriptor.validate_assets() {
            let refusal=match failure {
                RuntimeFailure::UnsupportedPackage => failure,
                _ => RuntimeFailure::AssetMismatch,
            };
            self.refusal=Some(refusal.clone());
            self.host.shutdown();
            return Err(refusal);
        }
        self.verified_launches=launches;
        Ok(())
    }
    pub(super) fn generate_once(&mut self,request:&StructuredGenerationRequest,cancelled:&AtomicBool)
        ->Result<RuntimeGeneration,RuntimeFailure> {
        if cancelled.load(Ordering::Acquire) {return Err(RuntimeFailure::Cancelled);}
        if let Ok(shaped)=serde_json::from_slice::<RawTemplateEnvelopeOwned>(&request.rendered_input) {
            if shaped.prompt.is_empty() || shaped.maximum_input_tokens==0 {
                return Err(RuntimeFailure::InferenceFailed);
            }
            let raw=self.host.generate_raw(&shaped,cancelled)
                .inspect_err(|error|native_runtime_failure(error,self.host.name(),shaped.prompt.len(),shaped.maximum_input_tokens))
                .map_err(|error|match error {
                    FactExtractionError::TimedOut(_) => RuntimeFailure::DeadlineExceeded,
                    FactExtractionError::NeedsSubdivision(_) => RuntimeFailure::RequestLimitExceeded,
                    FactExtractionError::MalformedResponse(_) => RuntimeFailure::MalformedOutput,
                    FactExtractionError::InferenceFailed(ref message) if message == "mootai request cancelled" => RuntimeFailure::Cancelled,
                    // `Unavailable` is the host saying its engine cannot serve: the backend
                    // state, not an inference failure.
                    FactExtractionError::Unavailable(_) => RuntimeFailure::UnavailableBackend,
                    _ => RuntimeFailure::InferenceFailed,
                })?;
            if cancelled.load(Ordering::Acquire) {return Err(RuntimeFailure::Cancelled);}
            return Ok(RuntimeGeneration {bytes:serde_json::to_vec(&RawTemplateOutput {raw_output:raw})
                .map_err(|_|RuntimeFailure::InferenceFailed)?,stop_reason:"complete".into(),
                input_tokens:None,output_tokens:None});
        }
        let extraction:FactExtractionRequest=serde_json::from_slice(&request.rendered_input)
            .map_err(|_|RuntimeFailure::InferenceFailed)?;
        let output=self.host.extract(&extraction,cancelled).map_err(|error|match error {
            // The Tiny client's cancel, mapped back as the raw branch does (Swift twin: NuExtractRuntimeBackendFactory).
            FactExtractionError::InferenceFailed(ref message) if message == "mootai request cancelled" => RuntimeFailure::Cancelled,
            // `Unavailable` is the host saying its engine cannot serve: the backend
            // state, not an inference failure.
            FactExtractionError::Unavailable(_) => RuntimeFailure::UnavailableBackend,
            _ => RuntimeFailure::InferenceFailed,
        })?;
        if cancelled.load(Ordering::Acquire) {return Err(RuntimeFailure::Cancelled);}
        Ok(RuntimeGeneration {bytes:serde_json::to_vec(&output).map_err(|_|RuntimeFailure::InferenceFailed)?,
            stop_reason:"complete".into(),input_tokens:None,output_tokens:None})
    }
}
// The shared runtime keeps finite admission categories. Preserve the native
// distinction (input admission versus incomplete output) in opt-in diagnostics.
fn native_runtime_failure(error:&FactExtractionError,host:&str,prompt_bytes:usize,maximum_input_tokens:usize) {
    if std::env::var("MOOT_NATIVE_FACT_DIAGNOSTICS").as_deref()!=Ok("1") {return;}
    let message=error.to_string();
    eprintln!("NATIVE_FACT_RUNTIME_FAILURE {}",serde_json::json!({
        "host":host,"errorCode":error.code(),"errorMessage":message.chars().take(1024).collect::<String>(),
        "errorMessageClipped":message.chars().count()>1024,"promptBytes":prompt_bytes,
        "maximumInputTokens":maximum_input_tokens
    }));
}
