use super::onnx_tiny_engine::OnnxTinyEngine;
use super::parse_first_json_object::parse_first_json_object;
use super::raw_batch::RawBatch;
use fact_extraction_kit::{FactExtractionError, FactExtractionRequest, FactExtractionResponse};

const EXTRACTION_TEMPLATE: &str = r#"{
  "facts": [{
    "subject": "",
    "predicate": "",
    "object": "",
    "evidence": ""
  }]
}"#;

impl OnnxTinyEngine {
    pub(crate) fn extract(
        &mut self,
        request: &FactExtractionRequest,
    ) -> Result<FactExtractionResponse, FactExtractionError> {
        if request.maximum_facts == 0
            || request.maximum_facts > self.spec.maximum_facts_per_source
            || request.source_text.chars().count() > self.spec.maximum_input_characters
        {
            return Err(FactExtractionError::InvalidRequest("request exceeds the configured NuExtract recipe".into()));
        }
        let prompt = format!(
            "<|input|>\n### Template:\n{EXTRACTION_TEMPLATE}\n### Text:\n{}\n\n<|output|>",
            request.source_text
        );
        let raw = self.generate_with_budget(&prompt, None, None)?;
        let batch = parse_first_json_object::<RawBatch>(&raw)
            .map_err(FactExtractionError::MalformedResponse)?;
        let raw_facts = batch.facts.or_else(|| batch.fact.map(|fact| vec![fact]))
            .ok_or_else(|| FactExtractionError::MalformedResponse("missing fact collection".into()))?;
        let candidates = raw_facts
            .into_iter()
            .filter(|raw| !raw.is_explicit_empty())
            .map(|raw| raw.into_candidate(&request.source_text))
            .collect();
        Ok(FactExtractionResponse {
            source_digest: request.source_digest.clone(),
            provider_id: self.spec.provider_id.clone(),
            model_id: self.spec.model_id.clone(),
            model_version: self.spec.model_version.clone(),
            schema_version: self.spec.schema_version.clone(),
            candidates,
        })
    }
}
