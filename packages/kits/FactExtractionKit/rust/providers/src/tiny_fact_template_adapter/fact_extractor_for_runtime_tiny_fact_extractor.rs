use fact_extraction_kit::{FactExtractionError, FactExtractionRequest, FactExtractionResponse, FactExtractorModelSpec, FactWorkBudget,
    ShapedFactExtractor, ShapedFactOutcome, ShapedFactRequest};

use super::RuntimeTinyFactExtractor;

impl fact_extraction_kit::FactExtractor for RuntimeTinyFactExtractor {
    fn execution_identity(&self)->Option<String> {
        Some(serde_json::json!(["native-template-execution-v1",self.execution_identity,
            self.shape_capabilities(),model_runtime_kit::raw_digest(&serde_json::to_vec(&crate::focused_template_router::TemplateQuestionBank::standard()).expect("serializable template bank"))]).to_string())
    }
    fn spec(&self)->&FactExtractorModelSpec { &self.spec }
    fn as_shaped(&self)->Option<&dyn ShapedFactExtractor> { Some(self) }
    fn extract(&self,request:&FactExtractionRequest)->Result<FactExtractionResponse,FactExtractionError> {
        let shaped=ShapedFactRequest::new(request.clone(),fact_extraction_kit::FactSourceRevision {
            estate_id:String::new(),source_id:request.source_id.clone(),content_digest:request.source_digest.clone(),context_revision:String::new()
        },Vec::new(),FactWorkBudget {maximum_input_tokens:6144,maximum_chunks:1,maximum_facts:request.maximum_facts,deadline_unix_milliseconds:None});
        let result=self.shaped.extract_shaped(&shaped)?;
        if !result.coverage.complete || result.outcome==ShapedFactOutcome::Rejected {
            return Err(FactExtractionError::NeedsSubdivision("Tiny response has incomplete or rejected work".into()));
        }
        Ok(result.response)
    }
}
