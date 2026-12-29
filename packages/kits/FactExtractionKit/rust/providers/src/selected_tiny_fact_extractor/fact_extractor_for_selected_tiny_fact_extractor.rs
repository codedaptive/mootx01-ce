use fact_extraction_kit::*;

use super::SelectedTinyFactExtractor;

impl FactExtractor for SelectedTinyFactExtractor {
    fn spec(&self) -> &FactExtractorModelSpec {
        &self.spec
    }
    fn execution_identity(&self) -> Option<String> {
        self.execution_identity.clone()
    }
    fn default_confidence_floor(&self) -> Option<f64> {
        self.default_confidence_floor
    }
    fn as_shaped(&self) -> Option<&dyn ShapedFactExtractor> {
        Some(self)
    }
    /// Its library, whose bits are checked and recorded at activation.
    fn template_library(&self) -> Option<&FactTemplateLibrary> {
        Some(&self.library)
    }
    fn extract(
        &self,
        r: &FactExtractionRequest,
    ) -> Result<FactExtractionResponse, FactExtractionError> {
        let request = ShapedFactRequest {
            source_access: FactSourceAccess::LOCAL_ONLY,
            request: r.clone(),
            source_revision: FactSourceRevision {
                estate_id: String::new(),
                source_id: r.source_id.clone(),
                content_digest: r.source_digest.clone(),
                context_revision: String::new(),
            },
            catalog_id: FactShapeCatalog::CATALOG_ID.into(),
            shape_ids: vec![],
            template_ids: None,
            language_hint: None,
            attribution: None,
            source_context: None,
            work_budget: FactWorkBudget {
                maximum_input_tokens: 6144,
                maximum_chunks: 256,
                maximum_facts: r.maximum_facts,
                deadline_unix_milliseconds: None,
            },
        };
        Ok(self.extract_shaped(&request)?.response)
    }
}
