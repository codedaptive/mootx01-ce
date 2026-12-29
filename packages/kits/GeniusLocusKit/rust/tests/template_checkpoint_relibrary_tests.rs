// codechi:test rit
//! A typed checkpoint staged under one template library, then continued by an
//! extractor on another (a re-exported selector package), restarts at byte
//! zero under the active library instead of failing the storage guard at
//! publish on every pass (CONTRACT C15). It is a module of the unit-group
//! program (`--test main`) and `fact_extraction_duty_tests` of the integration
//! program (`--test integration`). Each test's drain lease lives in the estate
//! that test opens, so the two never share one. Twin of Swift
//! `FactExtractionDutyTests.checkpointStagedUnderAnotherLibraryRestarts`.
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use fact_extraction_kit::contract::{FactExtractorKind, FactExtractorModelSpec};
use genius_locus_kit::{derivations::DerivationStore, EstateCoordinator};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::fact_query::{FactQuery, FactSourceScope, FactSourceState};
use locus_kit::frames::CaptureFrame;

const NOW: i64 = 1_700_000_000_000;

struct AllTemplates(Vec<String>);
impl fact_extraction_kit::FactSpanListSelector for AllTemplates {
    fn split(&self, text: &str, _: usize) -> Result<Vec<fact_extraction_kit::FactTemplateSourceSpan>, fact_extraction_kit::FactExtractionError> {
        Ok(vec![fact_extraction_kit::FactTemplateSourceSpan { text: text.into(), start_scalar: 0, end_scalar: text.chars().count() }])
    }
    fn find(&self, _: &str) -> Result<Vec<fact_extraction_kit::FactTemplateFinding>, fact_extraction_kit::FactExtractionError> {
        Ok(fact_extraction_kit::ordered_findings(self.0.iter()
            .map(|t| fact_extraction_kit::FactTemplateFinding { template: t.clone(), variant: None, confidence: 1.0 }).collect()))
    }
}

/// The occupation template with its v3 projection block, under `digest`, and a
/// generator that answers with the occupation fact whenever the span holds it,
/// counting those answers in `calls`.
fn extractor(digest: &str, calls: Arc<AtomicUsize>) -> Arc<fact_extraction_kit_providers::SelectedTinyFactExtractor> {
    let library = fact_extraction_kit::FactTemplateLibrary::new(vec![serde_json::from_value(serde_json::json!({
        "schema_version": 2, "template": "occupation", "parent": "Routine Activities", "shape": "factoid", "bit": 9,
        "fields": ["subject", "value", "qualifier"],
        "field_types": {"subject": "string", "value": "string", "qualifier": "string"},
        "required_fields": ["subject", "value"], "variants": {}, "fixed": {}, "extras": [],
        "slot_map": {"subject": ["subject"], "value": ["role", "employer"], "qualifier": ["employer"]},
        "projection": {"subject": ["subject"], "predicates": [
            {"predicate": "works_at", "object": "qualifier"}, {"predicate": "has_role", "object": "value"}]}
    })).unwrap()], digest.into()).unwrap();
    // 700 characters: the source is two chunks, so the first batch stages and does not publish.
    let model = FactExtractorModelSpec { provider_id: "test-provider".into(), model_id: "nuextract-test".into(),
        model_version: "q8".into(), schema_version: "kgfact-extraction-v1".into(),
        extractor_kind: FactExtractorKind::SpecializedModel, maximum_input_characters: 700, maximum_facts_per_source: 8 };
    Arc::new(fact_extraction_kit_providers::SelectedTinyFactExtractor::new(model, None, library,
        Arc::new(AllTemplates(vec!["occupation".into()])),
        Arc::new(move |prompt: &str, _: &fact_extraction_kit::FactWorkBudget| Ok(if prompt.contains("Acme") {
            calls.fetch_add(1, Ordering::SeqCst);
            r#"{"occupation":[{"subject":"Jane","value":"engineer","qualifier":"Acme"}]}"#
        } else {
            r#"{"occupation":[]}"#
        }.to_string()))))
}

#[test]
fn a_checkpoint_staged_under_another_template_library_restarts_under_the_active_one() {
    let mut coordinator = EstateCoordinator::new();
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coordinator.open(Arc::clone(&store) as Arc<dyn DrawerStore>, OwnerCredentials::new("template-relibrary"), 0, 100).unwrap();
    let storage = DrawerStore::storage(store.as_ref()).unwrap();
    genius_locus_kit::hydration::open_estate_layout(storage.as_ref()).unwrap();
    storage.open(&DerivationStore::schema_declaration()).unwrap();
    storage.open(&locus_kit::fact_derivation_binding::FactDerivationBindingStore::schema_declaration()).unwrap();
    coordinator.permit_fact_extraction_for_testing(&handle, NOW).unwrap();
    let source = coordinator.capture(&handle, CaptureFrame::new(
        format!("Jane is an engineer at Acme.{}", " Trailing filler content.".repeat(40)),
        CaptureChannel::Typed, "facts", LatticeAnchor::udc("000"), "test", "test-v1"), NOW).unwrap().id;

    let (first_calls, second_calls) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
    coordinator.activate_fact_extractor(extractor("lib-a", first_calls.clone()), "relibrary", &handle).unwrap();
    let first = coordinator.run_fact_extraction_batch(&handle, 16, NOW).unwrap();
    // Precondition: lib-a extracted the fact from the first chunk without a
    // failure and did not publish, so the checkpoint holds a lib-a candidate.
    assert_eq!((first.chunks_processed, first.facts_filed, first.failed_sources), (1, 0, 0));
    assert_eq!(first_calls.load(Ordering::SeqCst), 1);

    coordinator.activate_fact_extractor(extractor("lib-b", second_calls.clone()), "relibrary", &handle).unwrap();
    let mut filed = 0;
    for index in 1..16 {
        filed += coordinator.run_fact_extraction_batch(&handle, 16, NOW + index * 1000).unwrap().facts_filed;
        if filed > 0 { break; }
    }
    assert_eq!(filed, 1);
    // The fact sits in the first chunk, so lib-b saw it only because the
    // checkpoint restarted at byte zero.
    assert_eq!(second_calls.load(Ordering::SeqCst), 1);
    let query = FactQuery { catalog_id: fact_extraction_kit::FactShapeCatalog::CATALOG_ID.into(), shape_id: None,
        predicate_ids: vec!["works_at".into()], subject: None, text_query: None, max_fact_sensitivity: None,
        exportable_facts_only: false, template_mask: None, review_state: None, event_after: None, event_before: None, object: None, predicate: None,
        scope: FactSourceScope::SourceIDs(vec![source]), source_states: BTreeSet::from([FactSourceState::Current]),
        assertion_kinds: BTreeSet::from(["asserted".into()]), polarities: BTreeSet::from(["positive".into()]),
        modalities: BTreeSet::from(["factual".into(), "quoted".into()]), limit: 10, cursor: None };
    let page = coordinator.query_facts(&handle, &query, None).unwrap();
    assert_eq!(page.facts.iter().map(|r| r.canonical_value.template_payload.as_ref().map(|p| p.library_digest.clone()))
        .collect::<Vec<_>>(), vec![Some("lib-b".to_string())]);
    assert_eq!(page.facts.iter().map(|r| r.fact.object.clone()).collect::<Vec<_>>(), vec!["Acme".to_string()]);
}
