// codechi:test rit
//! Contract 2.0.0 C17 end to end through the duty: the judge's confidence is
//! the stored fact's confidence, the estate floor drops what is below it at
//! store time, every extracted fact is stored provisional, and accept and
//! decline settle it. Its own binary, so its batches never contend for the
//! drain lease with the other duty binaries. Twin of Swift
//! `FactReviewFloorTests`.
use std::sync::Arc;

use fact_extraction_kit::contract::{
    FactAssertionKind, FactCandidate, FactExtractionError, FactExtractionRequest, FactExtractionResponse,
    FactExtractor, FactExtractorKind, FactExtractorModelSpec,
};
use genius_locus_kit::{derivations::DerivationStore, EstateCoordinator, EstateHandle, VerbDispatchError};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::fact_query::{FactQuery, FactSourceScope, FactSourceState, KGFactReviewState};
use locus_kit::frames::CaptureFrame;
use locus_kit::kg_fact::KGFact;
use locus_kit::kg_fact_operational::KGConfidenceBand;

const NOW: i64 = 1_700_000_000_000;

fn spec() -> FactExtractorModelSpec {
    FactExtractorModelSpec {
        provider_id: "test-provider".into(), model_id: "tiny-test".into(), model_version: "q8".into(),
        schema_version: "kgfact-extraction-v1".into(), extractor_kind: FactExtractorKind::SpecializedModel,
        maximum_input_characters: 1_000_000, maximum_facts_per_source: 8,
    }
}

fn open(owner: &str) -> (EstateCoordinator, EstateHandle, Arc<InMemoryDrawerStore>) {
    let mut coordinator = EstateCoordinator::new();
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coordinator.open(Arc::clone(&store) as Arc<dyn DrawerStore>, OwnerCredentials::new(owner), 0, 100).unwrap();
    let storage = DrawerStore::storage(store.as_ref()).unwrap();
    genius_locus_kit::hydration::open_estate_layout(storage.as_ref()).unwrap();
    storage.open(&DerivationStore::schema_declaration()).unwrap();
    storage.open(&locus_kit::fact_derivation_binding::FactDerivationBindingStore::schema_declaration()).unwrap();
    coordinator.permit_fact_extraction_for_testing(&handle, NOW).unwrap();
    (coordinator, handle, store)
}

fn capture(coordinator: &EstateCoordinator, handle: &EstateHandle, body: &str) -> String {
    coordinator.capture(handle, CaptureFrame::new(body, CaptureChannel::Typed, "facts", LatticeAnchor::udc("000"),
        "test", "test-v1"), NOW).unwrap().id
}

/// Answers every source with the given candidates (subject, predicate, object, quote, confidence).
struct Untyped(FactExtractorModelSpec, Vec<(&'static str, &'static str, &'static str, &'static str, f64)>);
impl FactExtractor for Untyped {
    fn spec(&self) -> &FactExtractorModelSpec {
        &self.0
    }
    fn extract(&self, request: &FactExtractionRequest) -> Result<FactExtractionResponse, FactExtractionError> {
        let spec = spec();
        Ok(FactExtractionResponse {
            source_digest: request.source_digest.clone(), provider_id: spec.provider_id, model_id: spec.model_id,
            model_version: spec.model_version, schema_version: spec.schema_version,
            candidates: self.1.iter().map(|(subject, predicate, object, quote, confidence)| FactCandidate {
                source_attribution_proof: None, subject: (*subject).into(), predicate: (*predicate).into(),
                object: (*object).into(), evidence_quote: (*quote).into(), confidence: *confidence,
                assertion_kind: FactAssertionKind::Asserted, search_aliases: vec![],
            }).collect(),
        })
    }
}

struct OccupationOnly;
impl fact_extraction_kit::FactSpanListSelector for OccupationOnly {
    fn split(&self, text: &str, _: usize) -> Result<Vec<fact_extraction_kit::FactTemplateSourceSpan>, FactExtractionError> {
        Ok(vec![fact_extraction_kit::FactTemplateSourceSpan { text: text.into(), start_scalar: 0, end_scalar: text.chars().count() }])
    }
    fn find(&self, _: &str) -> Result<Vec<fact_extraction_kit::FactTemplateFinding>, FactExtractionError> {
        Ok(vec![fact_extraction_kit::FactTemplateFinding { template: "occupation".into(), variant: None, confidence: 0.75 }])
    }
}

/// Scores Jane 0.9 and everyone else 0.4.
struct NameJudge;
impl fact_extraction_kit::FactJudge for NameJudge {
    fn judge(&self, candidate: &fact_extraction_kit::FactJudgeCandidate, _: &str, _: &fact_extraction_kit::FactSourceAccess)
        -> Result<fact_extraction_kit::FactJudgment, FactExtractionError> {
        Ok(fact_extraction_kit::FactJudgment::Local {
            confidence: if candidate.fields.get("subject").map(String::as_str) == Some("Jane") { 0.9 } else { 0.4 },
        })
    }
}

fn occupation_extractor() -> Arc<fact_extraction_kit_providers::SelectedTinyFactExtractor> {
    occupation_extractor_with_cut(None)
}

fn occupation_extractor_with_cut(default_cut: Option<f64>) -> Arc<fact_extraction_kit_providers::SelectedTinyFactExtractor> {
    let library = fact_extraction_kit::FactTemplateLibrary::new(vec![serde_json::from_value(serde_json::json!({
        "schema_version": 2, "template": "occupation", "parent": "Routine Activities", "shape": "factoid", "bit": 9,
        "fields": ["subject", "value", "qualifier"],
        "field_types": {"subject": "string", "value": "string", "qualifier": "string"},
        "required_fields": ["subject", "value"], "variants": {}, "fixed": {}, "extras": [],
        "slot_map": {"subject": ["subject"], "value": ["role", "employer"], "qualifier": ["employer"]},
        "projection": {"subject": ["subject"], "predicates": [
            {"predicate": "works_at", "object": "qualifier"}, {"predicate": "has_role", "object": "value"}]}
    })).unwrap()], "review-floor-library".into()).unwrap();
    Arc::new(fact_extraction_kit_providers::SelectedTinyFactExtractor::new(spec(), None, library, Arc::new(OccupationOnly),
        Arc::new(|_: &str, _: &fact_extraction_kit::FactWorkBudget| Ok(
            r#"{"occupation":[{"subject":"Jane","value":"engineer","qualifier":"Acme"},{"subject":"Bob","value":"nurse","qualifier":"Mercy"}]}"#.to_string())))
        .with_judge(Arc::new(NameJudge), default_cut))
}

/// Swift: `unsetFloorTakesTheJudgeDefaultCut`.
#[test]
fn an_unset_floor_takes_the_judge_packages_default_cut_and_a_set_floor_wins() {
    let text = "Jane is an engineer at Acme. Bob is a nurse at Mercy.";
    let drain = |coordinator: &mut genius_locus_kit::EstateCoordinator, handle: &genius_locus_kit::EstateHandle| {
        let (mut filed, mut rejected) = (0, 0);
        for index in 0..16 {
            let report = coordinator.run_fact_extraction_batch(handle, 16, NOW + index * 1000).unwrap();
            filed += report.facts_filed;
            rejected += report.candidates_rejected;
            if filed > 0 { break; }
        }
        (filed, rejected)
    };
    // Unset: the judge's default cut 0.5 drops Bob's 0.4.
    let (mut coordinator, handle, _) = open("default-cut");
    assert_eq!(coordinator.stored_fact_confidence_floor(&handle).unwrap(), None);
    capture(&coordinator, &handle, text);
    coordinator.activate_fact_extractor(occupation_extractor_with_cut(Some(0.5)), "default-cut", &handle).unwrap();
    assert_eq!(drain(&mut coordinator, &handle), (1, 1));
    // Set, even to 0: the estate's floor wins over the package's default.
    let (mut coordinator, handle, _) = open("default-cut-set");
    coordinator.provision_fact_confidence_floor(&handle, 0.0, 0).unwrap();
    assert_eq!(coordinator.stored_fact_confidence_floor(&handle).unwrap(), Some(0.0));
    capture(&coordinator, &handle, text);
    coordinator.activate_fact_extractor(occupation_extractor_with_cut(Some(0.5)), "default-cut", &handle).unwrap();
    assert_eq!(drain(&mut coordinator, &handle), (2, 0));
}

#[test]
fn the_floor_is_zero_until_set_accepts_the_unit_interval_and_refuses_anything_else() {
    let (coordinator, handle, _) = open("floor-setting");
    assert_eq!(coordinator.provisioned_fact_confidence_floor(&handle).unwrap(), 0.0);
    coordinator.provision_fact_confidence_floor(&handle, 0.5, 0).unwrap();
    assert_eq!(coordinator.provisioned_fact_confidence_floor(&handle).unwrap(), 0.5);
    coordinator.provision_fact_confidence_floor(&handle, 1.0, 0).unwrap();
    for bad in [-0.01, 1.01, f64::NAN, f64::INFINITY] {
        assert!(coordinator.provision_fact_confidence_floor(&handle, bad, 0).is_err());
    }
    assert_eq!(coordinator.provisioned_fact_confidence_floor(&handle).unwrap(), 1.0);
    let table = coordinator.preference_table(&handle).unwrap();
    assert_eq!(table.setting("fact_confidence_floor").unwrap().as_deref(), Some("1.0"));
    table.set_setting("fact_confidence_floor", "not a number", 0).unwrap();
    assert_eq!(coordinator.provisioned_fact_confidence_floor(&handle).unwrap(), 0.0, "an unreadable value reads as the default");
}

#[test]
fn judge_confidence_is_stored_the_floor_drops_what_is_below_it_and_every_fact_is_provisional() {
    let (mut coordinator, handle, _) = open("judged-floor");
    let drawer = capture(&coordinator, &handle, "Jane is an engineer at Acme. Bob is a nurse at Mercy.");
    coordinator.provision_fact_confidence_floor(&handle, 0.5, 0).unwrap();
    coordinator.activate_fact_extractor(occupation_extractor(), "review-floor", &handle).unwrap();
    let (mut filed, mut rejected) = (0, 0);
    for index in 0..16 {
        let report = coordinator.run_fact_extraction_batch(&handle, 16, NOW + index * 1000).unwrap();
        filed += report.facts_filed;
        rejected += report.candidates_rejected;
        assert_eq!(report.failed_sources, 0);
        if filed > 0 { break; }
    }
    assert_eq!((filed, rejected), (1, 1), "Bob's 0.4 is below the floor");
    let facts: Vec<KGFact> = coordinator.recall_kg_facts(&handle).unwrap().into_iter()
        .filter(|f| f.source_drawer_id == drawer && f.predicate == "works_at").collect();
    assert_eq!(facts.len(), 1);
    assert!(facts[0].subject.eq_ignore_ascii_case("jane"));
    assert!(facts[0].is_provisional());
    assert_eq!(facts[0].confidence_band(), KGConfidenceBand::High);
    let query = FactQuery { catalog_id: fact_extraction_kit::FactShapeCatalog::CATALOG_ID.into(), shape_id: None,
        predicate_ids: vec!["works_at".into()], subject: None, text_query: None, max_fact_sensitivity: None,
        exportable_facts_only: false, object: None, predicate: None, template_mask: None,
        review_state: Some(KGFactReviewState::Provisional), event_after: None, event_before: None, scope: FactSourceScope::SourceIDs(vec![drawer]),
        source_states: [FactSourceState::Current].into(), assertion_kinds: ["asserted".to_string()].into(),
        polarities: ["positive".to_string()].into(), modalities: ["factual".to_string(), "quoted".to_string()].into(),
        limit: 10, cursor: None };
    let page = coordinator.query_facts(&handle, &query, None).unwrap();
    let payload = page.facts[0].canonical_value.template_payload.as_ref().unwrap();
    assert_eq!((payload.confidence, payload.finder_confidence), (Some(0.9), Some(0.75)));
}

#[test]
fn an_untyped_extractors_candidates_below_the_floor_are_dropped() {
    let (mut coordinator, handle, _) = open("untyped-floor");
    capture(&coordinator, &handle, "Jack's birthday is June 20th. Jack likes tea.");
    coordinator.provision_fact_confidence_floor(&handle, 0.5, 0).unwrap();
    coordinator.activate_fact_extractor(Arc::new(Untyped(spec(), vec![
        ("Jack", "birthday", "June 20th", "Jack's birthday is June 20th.", 0.97),
        ("Jack", "likes", "tea", "Jack likes tea.", 0.3),
    ])), "untyped-floor", &handle).unwrap();
    let report = coordinator.run_fact_extraction_batch(&handle, 16, NOW).unwrap();
    assert_eq!((report.facts_filed, report.candidates_rejected), (1, 1));
    let facts = coordinator.recall_kg_facts(&handle).unwrap();
    assert_eq!(facts.len(), 1);
    assert_eq!(facts[0].predicate, "birthday");
    assert!(facts[0].is_provisional());
    assert_eq!(facts[0].confidence_band(), KGConfidenceBand::Certain);
}

/// Twin of Swift `FactReviewFloorTests.budgetIsJudgedBeforeTheFloor`.
#[test]
fn a_chunk_that_fills_its_fact_budget_is_subdivided_even_when_the_floor_drops_some_of_it() {
    let (mut coordinator, handle, _) = open("budget-before-floor");
    capture(&coordinator, &handle, "Jack's birthday is June 20th. Jack likes tea.");
    coordinator.provision_fact_confidence_floor(&handle, 0.5, 0).unwrap();
    let mut narrow = spec();
    narrow.maximum_input_characters = 16_384;
    narrow.maximum_facts_per_source = 2;
    coordinator.activate_fact_extractor(Arc::new(Untyped(narrow, vec![
        ("Jack", "birthday", "June 20th", "Jack's birthday is June 20th.", 0.97),
        ("Jack", "likes", "tea", "Jack likes tea.", 0.4),
    ])), "budget-before-floor", &handle).unwrap();
    let report = coordinator.run_fact_extraction_batch(&handle, 16, NOW).unwrap();
    // Two candidates fill the budget of two: the chunk is subdivided, nothing is filed.
    assert_eq!((report.failed_sources, report.facts_filed), (1, 0));
    assert!(coordinator.recall_kg_facts(&handle).unwrap().is_empty());
}

#[test]
fn accept_clears_provisional_decline_retires_with_the_reason_and_neither_touches_a_settled_fact() {
    let (mut coordinator, handle, store) = open("accept-decline");
    let drawer = capture(&coordinator, &handle, "Jack's birthday is June 20th. Jill's birthday is May 2nd.");
    coordinator.activate_fact_extractor(Arc::new(Untyped(spec(), vec![
        ("Jack", "birthday", "June 20th", "Jack's birthday is June 20th.", 0.5),
        ("Jill", "birthday", "May 2nd", "Jill's birthday is May 2nd.", 0.5),
    ])), "accept-decline", &handle).unwrap();
    assert_eq!(coordinator.run_fact_extraction_batch(&handle, 16, NOW).unwrap().facts_filed, 2);
    let facts = coordinator.recall_kg_facts(&handle).unwrap();
    let jack = facts.iter().find(|f| f.subject == "Jack").unwrap().clone();
    let jill = facts.iter().find(|f| f.subject == "Jill").unwrap().clone();
    assert!(jack.is_provisional() && jill.is_provisional());

    coordinator.accept_kg_fact(&handle, &jack.id, "reviewer", NOW).unwrap();
    let accepted = coordinator.recall_kg_facts(&handle).unwrap().into_iter().find(|f| f.id == jack.id).unwrap();
    assert!(!accepted.is_provisional());
    assert_eq!(accepted.operational_bitmap, jack.operational_bitmap & !KGFact::PROVISIONAL_MASK);
    for result in [coordinator.accept_kg_fact(&handle, &jack.id, "reviewer", NOW),
                   coordinator.decline_kg_fact(&handle, &jack.id, "reviewer", None, NOW)] {
        assert!(matches!(result, Err(VerbDispatchError::FactNotProvisional { fact_id }) if fact_id == jack.id));
    }

    coordinator.decline_kg_fact(&handle, &jill.id, "reviewer", Some("wrong person"), NOW).unwrap();
    assert!(!coordinator.recall_kg_facts(&handle).unwrap().iter().any(|f| f.id == jill.id));
    let row = persistence_kit::row_key_derivation::deterministic_row_key(&jill.id);
    let events = store.audit_events_for_row(&row.to_string()).unwrap();
    let last = events.last().unwrap();
    assert_eq!((last.verb.as_str(), last.reason.as_deref()), ("retract", Some("declined: wrong person")));
    assert_eq!(EstateCoordinator::decline_reason(None), "declined");

    let manual = coordinator.add_kg_fact(&handle, "Jack", "lives_in", "Oslo", &drawer, NOW).unwrap();
    assert!(!manual.is_provisional());
    assert!(matches!(coordinator.accept_kg_fact(&handle, &manual.id, "reviewer", NOW),
        Err(VerbDispatchError::FactNotProvisional { .. })));
}
