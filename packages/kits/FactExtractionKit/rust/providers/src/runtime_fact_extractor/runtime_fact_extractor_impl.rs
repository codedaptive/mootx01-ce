use std::sync::Arc;
use fact_extraction_kit::{FactExtractionError,FactExtractorModelSpec,FactWorkBudget};
use model_runtime_kit::{ModelPackageDescriptor,ModelRuntimeManager,RuntimePriority,RuntimeReserveRequest,
    StructuredGenerationRequest,now_millis};
use uuid::Uuid;

use super::map_error::map_error;
use super::raw_template_wire::{RawTemplateEnvelope,RawTemplateOutput};

/// The shared process manager owns the physical worker. Each estate keeps its
/// own recipe and receives an immutable response.
pub struct RuntimeFactExtractor {
    pub(super) spec:FactExtractorModelSpec, pub(super) manager:Arc<ModelRuntimeManager>,
    pub(super) descriptor:ModelPackageDescriptor,pub(super) owner_id:String,pub(super) request_bytes:i64,
}
impl RuntimeFactExtractor {
    pub fn new(spec:FactExtractorModelSpec,manager:Arc<ModelRuntimeManager>,
        descriptor:ModelPackageDescriptor,owner_id:String,request_bytes:i64)->Self {
        Self {spec,manager,descriptor,owner_id,request_bytes}
    }

    /// The deadline of one Tiny request when the work budget states none, in
    /// milliseconds: 60 s for admission and prefill, plus 100 ms per output
    /// token the package allows, so a generation that runs to the output cap
    /// ends as that entry's incomplete output instead of failing the whole
    /// source on the deadline (the Core AI Tiny reached the 1,024-token cap in
    /// 68 s). Swift: `RuntimeFactExtractor.defaultDeadlineSeconds`.
    pub fn default_deadline_millis(output_limit: usize) -> i64 {
        60_000 + (output_limit as i64).saturating_mul(100)
    }

    /// Generate a rendered template through this extractor's existing runtime
    /// package and manager lease. This does not create a second engine.
    pub fn generate_prompt(&self, prompt:&str, budget:&FactWorkBudget)->Result<String,FactExtractionError> {
        if prompt.is_empty() || budget.maximum_input_tokens==0 || budget.maximum_facts==0 || budget.maximum_chunks==0 {
            return Err(FactExtractionError::InvalidRequest("shaped prompt has an empty input or work bound".into()));
        }
        let now=now_millis();
        let deadline=budget.deadline_unix_milliseconds.unwrap_or(now.saturating_add(Self::default_deadline_millis(self.descriptor.output_limit)));
        if deadline<=now { return Err(FactExtractionError::TimedOut("shaped request deadline elapsed".into())); }
        self.manager.register(self.descriptor.clone()).map_err(map_error)?;
        let lease=self.manager.reserve(RuntimeReserveRequest {owner_id:self.owner_id.clone(),
            package_id:self.descriptor.package_id.clone(),priority:RuntimePriority::Background,
            request_bytes:self.request_bytes,deadline_millis:deadline}).map_err(map_error)?;
        let result=(|| {
            let session=self.manager.session(&self.descriptor.package_id,&lease).map_err(map_error)?;
            // The request's deadline travels to the engine and its worker client:
            // the engine stops at it between tokens, and the client's exchange
            // watchdog is sized to it, so a generation that runs to the output
            // cap ends inside the deadline. Swift: `generatePrompt`.
            let envelope=RawTemplateEnvelope {prompt,maximum_input_tokens:budget.maximum_input_tokens,
                maximum_chunks:budget.maximum_chunks,maximum_facts:budget.maximum_facts,
                deadline_unix_milliseconds:Some(deadline)};
            let input=serde_json::to_vec(&envelope).map_err(|e|FactExtractionError::InvalidRequest(e.to_string()))?;
            let output=self.manager.generate(&session,&StructuredGenerationRequest {
                request_id:Uuid::new_v4(),rendered_input:input,
                maximum_output_tokens:self.descriptor.output_limit,deadline_millis:deadline
            }).map_err(map_error)?;
            serde_json::from_slice::<RawTemplateOutput>(&output.bytes).map(|value|value.raw_output)
                .map_err(|e|FactExtractionError::MalformedResponse(e.to_string()))
        })();
        self.manager.release(&lease);
        result
    }
}
