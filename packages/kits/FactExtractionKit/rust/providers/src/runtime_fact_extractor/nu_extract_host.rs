use std::sync::atomic::AtomicBool;
use fact_extraction_kit::{FactExtractionError,FactExtractionRequest,FactExtractionResponse,FactWorkBudget};
use crate::tiny_extraction_client::MootAINuExtractClient;

use super::raw_template_wire::RawTemplateEnvelopeOwned;

/// Where a runtime backend's Tiny engine runs.
pub(super) enum NuExtractHost {
    /// In the process's mootai child.
    MootAI(MootAINuExtractClient),
}
impl NuExtractHost {
    /// Each new child loads the engine afresh; the runtime re-checks the files
    /// after the first generation in that child.
    pub(super) fn launches(&self)->u64 {
        match self {
            Self::MootAI(client)=>client.launches(),
        }
    }
    pub(super) fn shutdown(&mut self) {
        match self {
            Self::MootAI(client)=>client.shutdown(),
        }
    }
    pub(super) fn worker_bytes(&self)->Option<i64> {
        match self {
            Self::MootAI(client)=>client.resident_bytes(),
        }
    }
    /// The engine's raw output for a shaped prompt and its whole budget.
    pub(super) fn generate_raw(&self,shaped:&RawTemplateEnvelopeOwned,cancelled:&AtomicBool)->Result<String,FactExtractionError> {
        let budget=FactWorkBudget {maximum_input_tokens:shaped.maximum_input_tokens,maximum_chunks:shaped.maximum_chunks,
            maximum_facts:shaped.maximum_facts,deadline_unix_milliseconds:shaped.deadline_unix_milliseconds};
        match self {
            Self::MootAI(client)=>client.generate_raw(&shaped.prompt,&budget,cancelled),
        }
    }
    pub(super) fn extract(&self,extraction:&FactExtractionRequest,cancelled:&AtomicBool)->Result<FactExtractionResponse,FactExtractionError> {
        match self {
            Self::MootAI(client)=>client.extract_cancellable(extraction,cancelled),
        }
    }
}

impl NuExtractHost {
    /// The host's name in the opt-in failure diagnostics.
    pub(super) fn name(&self)->&'static str {
        match self {
            Self::MootAI(_)=>"mootai",
        }
    }
}
