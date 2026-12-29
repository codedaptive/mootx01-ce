//! Shared setup for the P11 fact query consumer suites: the estate opener,
//! the source capture, the one-source batch, the deterministic extractor and
//! the source-scoped query.

use std::{collections::BTreeMap, sync::Arc};

use fact_extraction_kit::{
    CanonicalFactInput, CanonicalFactModality, CanonicalFactNormalizer, CanonicalFactPolarity,
    FactAssertionKind, FactCandidate, FactExtractionError, FactExtractionRequest,
    FactExtractionResponse, FactExtractor, FactExtractorKind, FactExtractorModelSpec,
    FactShapeCapability, FactShapeCatalog, FactShapeCoverage, ShapedFactCandidate,
    ShapedFactExtractor, ShapedFactOutcome, ShapedFactRequest, ShapedFactResult,
};
use genius_locus_kit::{EstateCoordinator, derivations::DerivationStore};
use locus_kit::{
    adjectives::AdjectiveSensitivity, drawer_operational::CaptureChannel, drawer_store::DrawerStore,
    drawer_store_inmemory::InMemoryDrawerStore, estate_types::{LatticeAnchor, OwnerCredentials},
    fact_derivation_binding::FactDerivationBindingStore, fact_enumeration::FactCanonicalValueStore,
    fact_query::{FactQuery, FactSourceScope, FactSourceState}, frames::CaptureFrame,
};

pub(super) const NOW: i64 = 1_800_000_000_000;

pub(super) fn open() -> (EstateCoordinator, genius_locus_kit::EstateHandle, Arc<InMemoryDrawerStore>) {
    let mut coordinator = EstateCoordinator::new();
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).expect("store"));
    let handle = coordinator.open(Arc::clone(&store) as Arc<dyn DrawerStore>,
        OwnerCredentials::new("p11-fact-query-consumer"), 0, 100).expect("open estate");
    let storage = DrawerStore::storage(store.as_ref()).expect("storage");
    genius_locus_kit::hydration::open_estate_layout(storage.as_ref()).expect("estate layout");
    storage.open(&DerivationStore::schema_declaration()).expect("derivation schema");
    storage.open(&FactDerivationBindingStore::schema_declaration()).expect("binding schema");
    storage.open(&FactCanonicalValueStore::schema_declaration()).expect("canonical fact schema");
    coordinator.permit_fact_extraction_for_testing(&handle, NOW).expect("permit fact extraction");
    (coordinator, handle, store)
}

pub(super) fn capture(coordinator: &EstateCoordinator, handle: &genius_locus_kit::EstateHandle,
    text: &str, lineage: uuid::Uuid, sensitivity: AdjectiveSensitivity, now: i64) -> String {
    let mut frame = CaptureFrame::new(text, CaptureChannel::Typed, "p11-fact-query",
        LatticeAnchor::udc("004"), "p11-fixture", "p11-fixture-v1");
    frame.lineage_id = Some(lineage);
    frame.sensitivity = sensitivity;
    // Fact extraction reads source text and lifecycle, not SSC facts.
    coordinator.estate_for(handle).unwrap().capture(frame, now).expect("capture source").id
}

pub(super) fn run_one(coordinator: &EstateCoordinator, handle: &genius_locus_kit::EstateHandle) -> genius_locus_kit::brain::fact_extraction_duty::FactExtractionBatchResult {
    coordinator.run_fact_extraction_batch(handle, 1, NOW).expect("one source batch")
}

pub(super) struct P11DutyExtractor { pub(super) spec: FactExtractorModelSpec, pub(super) reject_all: bool }
impl P11DutyExtractor {
    pub(super) fn new() -> Self { Self { spec: FactExtractorModelSpec { provider_id: "p11-fixture".into(),
        model_id: "canonical-test".into(), model_version: "1".into(), schema_version: "canonical-facts-v1".into(),
        extractor_kind: FactExtractorKind::SpecializedModel, maximum_input_characters: 12_000, maximum_facts_per_source: 8 }, reject_all: false } }

    fn candidates(&self, text: &str) -> Vec<FactCandidate> {
        if text.starts_with("Jacke works at Acme.") && text.contains("February 30") {
            return [("Jacke","works_at","Acme","Jacke works at Acme."),
                ("Lee","birthday_on","February 30, 1988","Lee's birthday is February 30, 1988.")].into_iter()
                .map(|(subject,predicate,object,evidence)|FactCandidate { source_attribution_proof: None,subject:subject.into(),predicate:predicate.into(),object:object.into(),
                    evidence_quote:evidence.into(),confidence:0.99,assertion_kind:FactAssertionKind::Asserted,search_aliases:vec![]}).collect();
        }
        let row = if text == "Jack's birthday is June 20." {
            Some(("Jack", "birthday_on", "June 20"))
        } else if text == "Jacke works at Northstar." {
            Some(("Jacke", "works_at", "Northstar"))
        } else if text == "Jacke works at Acme." {
            Some(("Jacke", "works_at", "Acme"))
        } else if text.contains("February 30") {
            Some(("Lee", "birthday_on", "February 30, 1988"))
        } else { None };
        row.map(|(subject, predicate, object)| vec![FactCandidate { source_attribution_proof: None, subject: subject.into(), predicate: predicate.into(),
            object: object.into(), evidence_quote: text.into(), confidence: 0.99,
            assertion_kind: FactAssertionKind::Asserted, search_aliases: vec![] }]).unwrap_or_default()
    }
}
impl FactExtractor for P11DutyExtractor {
    fn spec(&self) -> &FactExtractorModelSpec { &self.spec }
    fn as_shaped(&self) -> Option<&dyn ShapedFactExtractor> { Some(self) }
    fn extract(&self, request: &FactExtractionRequest) -> Result<FactExtractionResponse, FactExtractionError> {
        Ok(FactExtractionResponse { source_digest: request.source_digest.clone(), provider_id: self.spec.provider_id.clone(),
            model_id: self.spec.model_id.clone(), model_version: self.spec.model_version.clone(),
            schema_version: self.spec.schema_version.clone(), candidates: self.candidates(&request.source_text) })
    }
}
impl ShapedFactExtractor for P11DutyExtractor {
    fn shape_capabilities(&self) -> Vec<FactShapeCapability> {
        vec![FactShapeCapability { shape_ids: FactShapeCatalog::SHAPES.iter().map(|shape| shape.id.to_string()).collect(),
            languages: vec!["en".into()], text_only: true, maximum_input_tokens: 1024,
            supported_assertion_kinds: vec![FactAssertionKind::Asserted], template_adapter_id: "p11-test".into() }]
    }
    fn extract_shaped(&self, request: &ShapedFactRequest) -> Result<ShapedFactResult, FactExtractionError> {
        let mut response = self.extract(&request.request)?;
        let invalid_date = request.request.source_text.contains("February 30") || self.reject_all;
        let canonical_candidates: Vec<ShapedFactCandidate> = response.candidates.iter().filter_map(|candidate| {
            if self.reject_all {return None}
            CanonicalFactNormalizer::normalize(CanonicalFactInput { candidate, polarity: CanonicalFactPolarity::Positive,
                modality: CanonicalFactModality::Factual, attribution: None }).ok()
                .map(|canonical_value| ShapedFactCandidate { candidate: candidate.clone(), canonical_value, judge_source: Default::default() })
        }).collect();
        response.candidates=canonical_candidates.iter().map(|value|value.candidate.clone()).collect();
        let outcome=if canonical_candidates.is_empty() {if invalid_date {ShapedFactOutcome::Rejected}else{ShapedFactOutcome::CompleteEmpty}}else{ShapedFactOutcome::CompleteWithResults};
        let covered_spans_by_shape = request.shape_ids.iter().map(|shape| (shape.clone(),
            request.request.eligible_source_spans.clone())).collect::<BTreeMap<_, _>>();
        Ok(ShapedFactResult { response, canonical_candidates,
            coverage: FactShapeCoverage { requested_shape_ids: request.shape_ids.clone(), covered_spans_by_shape,
                unsupported_shape_ids: vec![], unattempted_shape_ids: vec![], complete: true },
            rejected_reasons: if invalid_date { vec!["invalidCalendarValue".into()] } else { vec![] },
            outcome, stop_reason: None })
    }
}

pub(super) fn source_query(source_id: &str) -> FactQuery {
    FactQuery {text_query:None,max_fact_sensitivity:None,exportable_facts_only:false,object:None,predicate:None,template_mask:None,review_state:None, event_after: None, event_before: None,
        catalog_id:FactShapeCatalog::CATALOG_ID.into(),shape_id:None,predicate_ids:vec!["works_at".into(),"birthday_on".into()],subject:None,
        scope:FactSourceScope::SourceIDs(vec![source_id.into()]),source_states:[FactSourceState::Current].into_iter().collect(),
        assertion_kinds:["asserted".into()].into_iter().collect(),polarities:["positive".into()].into_iter().collect(),
        modalities:["factual".into()].into_iter().collect(),limit:10,cursor:None}
}
