// codechi:test rit
use std::sync::{Arc, Mutex};
use fact_extraction_kit::*;
use genius_locus_kit::{EstateCoordinator, EstateHandle,
    derivations::{DerivationStore, DerivationResult, DerivationOutcome}};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use persistence_kit::{Column, StoragePredicate, TypedValue};

const NOW: i64 = 1_700_000_000_000;
const SOURCE: &str = "Zoë's birthday is June 20. Zoë works at Acme.";
const PACKAGE: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

fn open() -> (EstateCoordinator, EstateHandle, Arc<InMemoryDrawerStore>) {
    let mut coordinator = EstateCoordinator::new();
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coordinator.open(Arc::clone(&store) as Arc<dyn DrawerStore>,
        OwnerCredentials::new("p09-duty"), 0, 100).unwrap();
    let storage = DrawerStore::storage(store.as_ref()).unwrap();
    genius_locus_kit::hydration::open_estate_layout(storage.as_ref()).unwrap();
    storage.open(&DerivationStore::schema_declaration()).unwrap();
    storage.open(&locus_kit::fact_derivation_binding::FactDerivationBindingStore::schema_declaration()).unwrap();
    coordinator.permit_fact_extraction_for_testing(&handle, NOW).unwrap();
    (coordinator, handle, store)
}
fn capture(coordinator: &EstateCoordinator, handle: &EstateHandle) -> String {
    coordinator.capture(handle, CaptureFrame::new(SOURCE, CaptureChannel::Typed, "facts",
        LatticeAnchor::udc("000"), "test", "test-v1"), NOW).unwrap().id
}
fn policy(mode: FactQualificationMode) -> FactQualificationPolicy {
    FactQualificationPolicy { mode, profile_id: "p09-contract-only-en-v1".into(),
        qualified_for_filtering: true, languages: vec!["en".into()], positive_threshold: 0.8,
        negative_threshold: 0.2 }
}

#[test]
fn shadow_positive_and_error_fallback_are_consumed_by_the_real_duty() {
    for scenario in ["shadow", "positive", "failure"] {
        let (mut coordinator, handle, store) = open();
        let id = capture(&coordinator, &handle);
        let qualifier = Arc::new(Qualifier::new(scenario));
        let extractor = Arc::new(Extractor::new());
        coordinator.activate_fact_extractor(Arc::clone(&extractor) as Arc<dyn FactExtractor>,
            "p09-canonical-test-v1", &handle).unwrap();
        coordinator.activate_fact_qualifier(Arc::clone(&qualifier) as Arc<dyn FactQualifier>,
            policy(if scenario == "shadow" { FactQualificationMode::Shadow } else { FactQualificationMode::Filter }), Some("en".into()), &handle).unwrap();
        let report = coordinator.run_fact_extraction_batch(&handle, 16, NOW).unwrap();
        assert_eq!(report.facts_filed, 1, "{scenario}");
        assert_eq!(report.failed_sources, 0); assert_eq!(report.candidates_rejected, 0);
        let seen = qualifier.requests.lock().unwrap();
        assert_eq!(seen.len(), 1); assert_eq!(seen[0].source.request.source_id, id);
        assert_eq!(seen[0].source.request.source_text, SOURCE);
        let calls = extractor.shaped_requests.lock().unwrap();
        assert_eq!(calls.len(), 1, "{scenario}"); assert_eq!(*extractor.legacy_calls.lock().unwrap(), 0);
        let expected: Vec<String> = if scenario == "positive" { vec!["birthday".into()] }
            else { FactShapeCatalog::SHAPES.iter().map(|s| s.id.to_string()).collect() };
        assert_eq!(calls[0].shape_ids, expected);
        let facts = store.all_kg_facts().unwrap();
        assert_eq!(facts.len(), 1); assert_eq!(facts[0].source_drawer_id, id);
        assert_eq!(facts[0].evidence_quote, "Zoë's birthday is June 20.");
    }
}

#[test]
fn full_negative_is_accepted_qualification_not_empty_or_rejected_extraction() {
    let (mut coordinator, handle, store) = open();
    let id = capture(&coordinator, &handle);
    let qualifier = Arc::new(Qualifier::new("negative")); let extractor = Arc::new(Extractor::new());
    coordinator.activate_fact_extractor(Arc::clone(&extractor) as Arc<dyn FactExtractor>,
        "p09-canonical-test-v1", &handle).unwrap();
    coordinator.activate_fact_qualifier(Arc::clone(&qualifier) as Arc<dyn FactQualifier>, policy(FactQualificationMode::Filter), Some("en".into()), &handle).unwrap();
    let report = coordinator.run_fact_extraction_batch(&handle, 16, NOW).unwrap();
    assert_eq!(report.facts_filed, 0); assert_eq!(report.completed_sources, 0);
    assert_eq!(report.failed_sources, 0); assert_eq!(report.candidates_rejected, 0);
    assert_eq!(qualifier.requests.lock().unwrap().len(), 1);
    assert!(extractor.shaped_requests.lock().unwrap().is_empty()); assert_eq!(*extractor.legacy_calls.lock().unwrap(), 0);
    let storage = DrawerStore::storage(store.as_ref()).unwrap();
    let rows = storage.row_store().query("derivation_results", Some(&StoragePredicate::And(vec![
        StoragePredicate::Eq(Column::new("derivation_results", "source_id"), TypedValue::Text(id.clone())),
        StoragePredicate::Eq(Column::new("derivation_results", "task_id"), TypedValue::Text("fact-qualification".into())),
    ])), &[], Some(8), None).unwrap();
    let results: Vec<DerivationResult> = rows.iter().map(|row| {
        match row.get("envelope") {
            Some(TypedValue::Blob(bytes)) => serde_json::from_slice(bytes).unwrap(),
            _ => panic!("missing qualification envelope"),
        }
    }).collect();
    assert_eq!(results.len(), 1); let result = &results[0];
    assert_eq!(result.outcome, DerivationOutcome::FilteredNegative);
    assert!(result.artifact_refs.is_empty());
    assert_eq!(result.work_key.semantic_recipe_id, "shape-classifier-v1");
    assert_eq!(result.work_key.catalog_id, FactShapeCatalog::CATALOG_ID);
    assert_eq!(result.package_id, qualifier.package_id()); assert_eq!(result.provider_recipe_id, qualifier.provider_recipe_id());
    assert_eq!(result.quality_profile_id, "p09-contract-only-en-v1");
    assert!(result.coverage.complete && result.coverage.omitted_ranges.is_empty());
    let requested: std::collections::HashSet<_> = result.coverage.requested_shape_ids.iter().map(String::as_str).collect();
    let expected: std::collections::HashSet<_> = FactShapeCatalog::SHAPES.iter().map(|s| s.id).collect();
    assert_eq!(requested, expected);
    for shape in FactShapeCatalog::SHAPES {
        let ranges = result.coverage.covered_ranges_by_shape.get(shape.id).unwrap();
        assert_eq!(ranges.len(), 1); assert_eq!(ranges[0].start, 0); assert_eq!(ranges[0].end, SOURCE.len() as i64);
    }
    let accepted = DerivationStore::new(storage).accepted(&result.work_key).unwrap().unwrap();
    assert_eq!(accepted.result_id, result.result_id);
    let drawer = store.get_drawer(&id).unwrap().unwrap();
    assert!(!drawer.are_facts_extracted()); assert_eq!(drawer.operational_bitmap & (1 << 29), 0);
    assert!(store.all_kg_facts().unwrap().is_empty());
    coordinator.run_fact_extraction_batch(&handle, 16, NOW + 1000).unwrap();
    assert_eq!(qualifier.requests.lock().unwrap().len(), 1);
    assert!(extractor.shaped_requests.lock().unwrap().is_empty()); assert_eq!(*extractor.legacy_calls.lock().unwrap(), 0);
}

#[test]
fn negative_first_chunk_skips_extractor_and_later_birthday_is_saved() {
    let (mut coordinator,handle,store)=open();
    let body=format!("{}\n{}", "No personal facts in this filler passage. ".repeat(20), SOURCE);
    let id=coordinator.capture(&handle,CaptureFrame::new(&body,CaptureChannel::Typed,"facts",
        LatticeAnchor::udc("000"),"test","test-v1"),NOW).unwrap().id;
    let qualifier=Arc::new(Qualifier::new("later-positive"));
    let mut small=Extractor::new();small.spec.maximum_input_characters=256;
    let extractor=Arc::new(small);
    coordinator.activate_fact_extractor(extractor.clone() as Arc<dyn FactExtractor>,"p09-chunk-negative-v1",&handle).unwrap();
    coordinator.activate_fact_qualifier(qualifier.clone() as Arc<dyn FactQualifier>,
        policy(FactQualificationMode::Filter),Some("en".into()),&handle).unwrap();
    let mut filed=0;
    for pass in 0..32 {
        let report=coordinator.run_fact_extraction_batch(&handle,1,NOW+pass*1000).unwrap();
        assert_eq!(report.failed_sources,0);
        filed+=report.facts_filed;
        if pass==0 {
            assert_eq!(qualifier.requests.lock().unwrap().len(),1);
            assert!(extractor.shaped_requests.lock().unwrap().is_empty(),"negative first chunk must not invoke extraction");
            assert!(!store.get_drawer(&id).unwrap().unwrap().are_facts_extracted(),"a chunk negative cannot settle its source");
        }
        if store.get_drawer(&id).unwrap().unwrap().are_facts_extracted() {break;}
    }
    assert_eq!(filed,1);
    let calls=extractor.shaped_requests.lock().unwrap();
    assert!(!calls.is_empty());
    assert!(calls.iter().all(|r|r.request.source_text.contains("Zoë's birthday is June 20.")));
    assert_eq!(*extractor.legacy_calls.lock().unwrap(),0);
    let facts=store.all_kg_facts().unwrap();
    assert_eq!(facts.len(),1);assert_eq!(facts[0].source_drawer_id,id);
    assert_eq!(facts[0].evidence_quote,"Zoë's birthday is June 20.");
    assert!(store.get_drawer(&id).unwrap().unwrap().are_facts_extracted());
    let storage=DrawerStore::storage(store.as_ref()).unwrap();
    let rows=storage.row_store().query("derivation_results",Some(&StoragePredicate::And(vec![
        StoragePredicate::Eq(Column::new("derivation_results","source_id"),TypedValue::Text(id)),
        StoragePredicate::Eq(Column::new("derivation_results","task_id"),TypedValue::Text("fact-qualification".into())),
    ])),&[],None,None).unwrap();
    let decisions:Vec<DerivationResult>=rows.iter().map(|r|match r.get("envelope") {
        Some(TypedValue::Blob(b))=>serde_json::from_slice(b).unwrap(),_=>panic!("missing decision")
    }).collect();
    assert!(decisions.iter().any(|r|r.coverage.qualification_scope(body.len()).is_some_and(|s|s.start==0&&s.end<body.len() as i64)));
    assert!(decisions.iter().all(|r|r.coverage.reason.as_deref().is_some_and(|s|s.starts_with("qualification-scope-v1:"))),"no whole-source negative may be saved");
}

struct Qualifier { scenario: String, requests: Mutex<Vec<FactQualificationRequest>> }
impl Qualifier { fn new(scenario: &str) -> Self { Self { scenario: scenario.into(), requests: Mutex::new(vec![]) } } }
impl FactQualifier for Qualifier {
    fn package_id(&self) -> &str { PACKAGE }
    fn provider_recipe_id(&self) -> &str { "p09-test-classifier-v1" }
    fn task_recipe_id(&self) -> &str { "fact-qualification-shapes-v1" }
    fn qualify(&self, request: &FactQualificationRequest) -> Result<FactQualificationResult, FactExtractionError> {
        self.requests.lock().unwrap().push(request.clone());
        if self.scenario == "failure" { return Err(FactExtractionError::InferenceFailed("fixture".into())); }
        let scores = request.labels().iter().map(|label| FactQualificationScore { shape_id: label.id.clone(),
            score: if (self.scenario == "positive" || self.scenario == "later-positive" && request.source.request.source_text.contains("Zoë's birthday is June 20.")) && label.id == "birthday" { 0.95 } else { 0.05 } }).collect();
        Ok(FactQualificationResult { input_identity: request.input_identity(), package_id: PACKAGE.into(),
            provider_recipe_id: self.provider_recipe_id().into(), catalog_id: FactShapeCatalog::CATALOG_ID.into(),
            catalog_version: FactShapeCatalog::VERSION, catalog_digest: FactShapeCatalog::DIGEST.into(),
            scores, covered_spans: request.source.request.eligible_source_spans.clone(), truncated: false })
    }
}
struct Extractor { spec: FactExtractorModelSpec, legacy_calls: Mutex<usize>, shaped_requests: Mutex<Vec<ShapedFactRequest>> }
impl Extractor {
    fn new() -> Self { Self { spec: FactExtractorModelSpec { provider_id: "p09-test".into(), model_id: "p09-shaped-test".into(),
        model_version: "1".into(), schema_version: "canonical-facts-v1".into(), extractor_kind: FactExtractorKind::SpecializedModel,
        maximum_input_characters: 12_000, maximum_facts_per_source: 8 }, legacy_calls: Mutex::new(0), shaped_requests: Mutex::new(vec![]) } }
    fn response(&self, request: &FactExtractionRequest) -> FactExtractionResponse {
        FactExtractionResponse { source_digest: request.source_digest.clone(), provider_id: self.spec.provider_id.clone(),
            model_id: self.spec.model_id.clone(), model_version: self.spec.model_version.clone(), schema_version: self.spec.schema_version.clone(),
            candidates: vec![FactCandidate { source_attribution_proof: None, subject: "Zoë".into(), predicate: "birthday_on".into(), object: "June 20".into(),
                evidence_quote: "Zoë's birthday is June 20.".into(), confidence: 0.95, assertion_kind: FactAssertionKind::Asserted,
                search_aliases: vec![] }] }
    }
}
impl FactExtractor for Extractor {
    fn spec(&self) -> &FactExtractorModelSpec { &self.spec }
    fn as_shaped(&self) -> Option<&dyn ShapedFactExtractor> { Some(self) }
    fn extract(&self, request: &FactExtractionRequest) -> Result<FactExtractionResponse, FactExtractionError> {
        *self.legacy_calls.lock().unwrap() += 1; Ok(self.response(request))
    }
}
impl ShapedFactExtractor for Extractor {
    fn shape_capabilities(&self) -> Vec<FactShapeCapability> {
        vec![FactShapeCapability { shape_ids: FactShapeCatalog::SHAPES.iter().map(|s| s.id.to_string()).collect(), languages: vec!["en".into()],
            text_only: true, maximum_input_tokens: 1024, supported_assertion_kinds: vec![FactAssertionKind::Asserted], template_adapter_id: "p09-test".into() }]
    }
    fn extract_shaped(&self, request: &ShapedFactRequest) -> Result<ShapedFactResult, FactExtractionError> {
        self.shaped_requests.lock().unwrap().push(request.clone());
        let response = self.response(&request.request);
        let value = CanonicalFactValue { template_payload: None, source_attribution_proof: None, catalog_id: FactShapeCatalog::CATALOG_ID.into(), catalog_digest: FactShapeCatalog::DIGEST.into(),
            shape_id: "birthday".into(), predicate_id: "birthday_on".into(), value_type: CanonicalFactValueType::Date,
            normalized_value: "--06-20".into(), temporal_precision: Some(CanonicalTemporalPrecision::MonthDay), assertion_kind: FactAssertionKind::Asserted,
            polarity: CanonicalFactPolarity::Positive, modality: CanonicalFactModality::Factual, attribution: Some("user".into()), payload_version: 1 };
        Ok(ShapedFactResult { canonical_candidates: vec![ShapedFactCandidate { candidate: response.candidates[0].clone(), canonical_value: value, judge_source: Default::default() }], response,
            coverage: FactShapeCoverage { requested_shape_ids: request.shape_ids.clone(),
                covered_spans_by_shape: request.shape_ids.iter().map(|id| (id.clone(), request.request.eligible_source_spans.clone())).collect(),
                unsupported_shape_ids: vec![], unattempted_shape_ids: vec![], complete: true },
            rejected_reasons: vec![], outcome: ShapedFactOutcome::CompleteWithResults, stop_reason: None })
    }
}
