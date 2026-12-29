use fact_extraction_kit::{FactExtractionError,FactExtractionRequest,FactExtractionResponse,FactExtractor,FactExtractorModelSpec};
use model_runtime_kit::{RuntimePriority,RuntimeReserveRequest,StructuredGenerationRequest,now_millis};
use uuid::Uuid;

use super::map_error::map_error;
use super::RuntimeFactExtractor;

impl FactExtractor for RuntimeFactExtractor {
    fn execution_identity(&self)->Option<String> { Some(self.descriptor.package_id.clone()) }
    fn spec(&self)->&FactExtractorModelSpec {&self.spec}
    fn extract(&self,request:&FactExtractionRequest)->Result<FactExtractionResponse,FactExtractionError> {
        self.manager.register(self.descriptor.clone()).map_err(map_error)?;
        let deadline=now_millis()+Self::default_deadline_millis(self.descriptor.output_limit);
        let lease=self.manager.reserve(RuntimeReserveRequest {owner_id:self.owner_id.clone(),
            package_id:self.descriptor.package_id.clone(),priority:RuntimePriority::Background,
            request_bytes:self.request_bytes,deadline_millis:deadline}).map_err(map_error)?;
        let result=(|| {
            let session=self.manager.session(&self.descriptor.package_id,&lease).map_err(map_error)?;
            let input=serde_json::to_vec(request).map_err(|e|FactExtractionError::InvalidRequest(e.to_string()))?;
            let output=self.manager.generate(&session,&StructuredGenerationRequest {
                request_id:Uuid::new_v4(),rendered_input:input,
                maximum_output_tokens:self.descriptor.output_limit,deadline_millis:deadline
            }).map_err(map_error)?;
            let response:FactExtractionResponse=serde_json::from_slice(&output.bytes)
                .map_err(|e|FactExtractionError::MalformedResponse(e.to_string()))?;
            if response.source_digest!=request.source_digest || response.provider_id!=self.spec.provider_id
                || response.model_id!=self.spec.model_id || response.model_version!=self.spec.model_version
                || response.schema_version!=self.spec.schema_version {
                return Err(FactExtractionError::MalformedResponse(
                    "runtime response identity differs from request or recipe".into()));
            }
            Ok(response)
        })();
        self.manager.release(&lease);
        result
    }
}
