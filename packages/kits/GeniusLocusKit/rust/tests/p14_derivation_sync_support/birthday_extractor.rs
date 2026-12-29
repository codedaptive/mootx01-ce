// The deterministic fixture extractor: one birthday candidate for the fixture text.

use std::sync::atomic::{AtomicUsize, Ordering};

use fact_extraction_kit::{CanonicalFactInput, CanonicalFactModality, CanonicalFactNormalizer,
    CanonicalFactPolarity, FactAssertionKind, FactCandidate, FactExtractionError,
    FactExtractionRequest, FactExtractionResponse, FactExtractor, FactExtractorKind,
    FactExtractorModelSpec, FactShapeCapability, FactShapeCatalog, FactShapeCoverage,
    ShapedFactCandidate, ShapedFactExtractor, ShapedFactOutcome, ShapedFactRequest,
    ShapedFactResult};

use super::shared_fixture::fixture;

/// `confidence` is the one candidate's confidence (the band follows it).
pub(crate) struct BirthdayExtractor { pub(crate) spec: FactExtractorModelSpec, pub(crate) calls: AtomicUsize, pub(super) rejected_reasons: Vec<String>, pub(crate) confidence: f64 }
impl BirthdayExtractor {
    pub(crate) fn new() -> Self { Self { spec: FactExtractorModelSpec {
        provider_id: "p14-deterministic".into(), model_id: "birthday-fixture".into(),
        model_version: "1".into(), schema_version: "canonical-facts-v1".into(),
        extractor_kind: FactExtractorKind::SpecializedModel,
        maximum_input_characters: 12_000, maximum_facts_per_source: 8,
    }, calls: AtomicUsize::new(0), rejected_reasons: vec![], confidence: 0.99 } }
}
impl FactExtractor for BirthdayExtractor {
    fn spec(&self) -> &FactExtractorModelSpec { &self.spec }
    fn as_shaped(&self) -> Option<&dyn ShapedFactExtractor> { Some(self) }
    fn extract(&self, request: &FactExtractionRequest) -> Result<FactExtractionResponse, FactExtractionError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let candidates = if request.source_text == fixture()["sourceText"].as_str().unwrap() {
            vec![FactCandidate { source_attribution_proof: None, subject: "Jack".into(), predicate: "birthday_on".into(),
                object: "June 20".into(), evidence_quote: request.source_text.clone(),
                confidence: self.confidence, assertion_kind: FactAssertionKind::Asserted, search_aliases: vec![] }]
        } else { vec![] };
        Ok(FactExtractionResponse { source_digest: request.source_digest.clone(),
            provider_id: self.spec.provider_id.clone(), model_id: self.spec.model_id.clone(),
            model_version: self.spec.model_version.clone(), schema_version: self.spec.schema_version.clone(),
            candidates })
    }
}
impl ShapedFactExtractor for BirthdayExtractor {
    fn shape_capabilities(&self) -> Vec<FactShapeCapability> {
        vec![FactShapeCapability { shape_ids: FactShapeCatalog::SHAPES.iter().map(|s| s.id.into()).collect(),
            languages: vec!["en".into()], text_only: true, maximum_input_tokens: 1024,
            supported_assertion_kinds: vec![FactAssertionKind::Asserted],
            template_adapter_id: "p14-fixture".into() }]
    }
    fn extract_shaped(&self, request: &ShapedFactRequest) -> Result<ShapedFactResult, FactExtractionError> {
        let response = self.extract(&request.request)?;
        let canonical_candidates = response.candidates.iter().map(|candidate| {
            let canonical_value = CanonicalFactNormalizer::normalize(CanonicalFactInput {
                candidate, polarity: CanonicalFactPolarity::Positive,
                modality: CanonicalFactModality::Factual, attribution: None,
            }).expect("fixture canonical birthday");
            ShapedFactCandidate { candidate: candidate.clone(), canonical_value, judge_source: Default::default() }
        }).collect();
        Ok(ShapedFactResult { response, canonical_candidates,
            coverage: FactShapeCoverage { requested_shape_ids: request.shape_ids.clone(),
                covered_spans_by_shape: request.shape_ids.iter().map(|id|
                    (id.clone(), request.request.eligible_source_spans.clone())).collect(),
                unsupported_shape_ids: vec![], unattempted_shape_ids: vec![], complete: true },
            rejected_reasons: self.rejected_reasons.clone(), outcome: ShapedFactOutcome::CompleteWithResults, stop_reason: None })
    }
}
