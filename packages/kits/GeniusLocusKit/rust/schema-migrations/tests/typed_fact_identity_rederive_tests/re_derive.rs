// codechi:test rit
//! End to end: a marked source re-derives under the current revision through the duty.
use std::sync::Arc;

use fact_extraction_kit::FactShapeCatalog;
use genius_locus_kit::derivations::{DerivationOutcome, DerivationStore, FactDerivationAdapter};
use genius_locus_kit_migrations::{rederive_retired_typed_fact_results, retired_typed_target_policy_revision};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::CaptureFrame;
use persistence_kit::TypedValue;

use super::support::{accept_typed, fixture, NOW};

/// A shaped extractor that settles every source complete and empty.
struct EmptyShapedExtractor(fact_extraction_kit::FactExtractorModelSpec);
impl fact_extraction_kit::FactExtractor for EmptyShapedExtractor {
    fn spec(&self) -> &fact_extraction_kit::FactExtractorModelSpec { &self.0 }
    fn as_shaped(&self) -> Option<&dyn fact_extraction_kit::ShapedFactExtractor> { Some(self) }
    fn extract(&self, request: &fact_extraction_kit::FactExtractionRequest)
        -> Result<fact_extraction_kit::FactExtractionResponse, fact_extraction_kit::FactExtractionError> {
        Ok(fact_extraction_kit::FactExtractionResponse { source_digest: request.source_digest.clone(),
            provider_id: self.0.provider_id.clone(), model_id: self.0.model_id.clone(), model_version: self.0.model_version.clone(),
            schema_version: self.0.schema_version.clone(), candidates: vec![] })
    }
}
impl fact_extraction_kit::ShapedFactExtractor for EmptyShapedExtractor {
    fn shape_capabilities(&self) -> Vec<fact_extraction_kit::FactShapeCapability> {
        vec![fact_extraction_kit::FactShapeCapability { shape_ids: FactShapeCatalog::SHAPES.iter().map(|shape| shape.id.to_string()).collect(),
            languages: vec!["en".into()], text_only: true, maximum_input_tokens: 1024,
            supported_assertion_kinds: vec![fact_extraction_kit::FactAssertionKind::Asserted], template_adapter_id: "rederive-test".into() }]
    }
    fn extract_shaped(&self, request: &fact_extraction_kit::ShapedFactRequest)
        -> Result<fact_extraction_kit::ShapedFactResult, fact_extraction_kit::FactExtractionError> {
        use fact_extraction_kit::FactExtractor as _;
        let response = self.extract(&request.request)?;
        Ok(fact_extraction_kit::ShapedFactResult { response, canonical_candidates: vec![],
            coverage: fact_extraction_kit::FactShapeCoverage { requested_shape_ids: request.shape_ids.clone(),
                covered_spans_by_shape: request.shape_ids.iter().map(|shape| (shape.clone(), request.request.eligible_source_spans.clone())).collect(),
                unsupported_shape_ids: vec![], unattempted_shape_ids: vec![], complete: true },
            rejected_reasons: vec![], outcome: fact_extraction_kit::ShapedFactOutcome::CompleteEmpty, stop_reason: None })
    }
}

/// End to end on a fixture estate: the duty settles a
/// source under the current revision; the estate is then put in the state an
/// older Rust build left (the checkpoint `CompletedEmpty`, bit 28 set,
/// the accepted typed result under the retired revision only). The pass
/// marks it, the next duty batch re-derives it under the current revision
/// with bit 28 set again, and a second pass marks nothing.
#[test]
fn a_marked_source_re_derives_under_the_current_revision() {
    let mut f = fixture();
    let spec = fact_extraction_kit::FactExtractorModelSpec { provider_id: "rederive-provider".into(), model_id: "rederive".into(),
        model_version: "1".into(), schema_version: "canonical-facts-v1".into(),
        extractor_kind: fact_extraction_kit::FactExtractorKind::SpecializedModel,
        maximum_input_characters: 12_000, maximum_facts_per_source: 8 };
    let id = f.coordinator.capture(&f.handle,
        CaptureFrame::new("A friendly hello.", CaptureChannel::Typed, "facts", LatticeAnchor::udc("000"), "rederive", "test-v1"), NOW)
        .expect("capture source").id;
    f.coordinator.activate_fact_extractor(Arc::new(EmptyShapedExtractor(spec)), "rederive-recipe", &f.handle).unwrap();
    f.coordinator.permit_fact_extraction_for_testing(&f.handle, NOW).unwrap();
    let first = f.coordinator.run_fact_extraction_batch(&f.handle, 16, NOW).unwrap();
    assert_eq!(first.completed_sources, 1);
    let drawer = f.store.get_drawer(&id).unwrap().unwrap();
    assert!(drawer.are_facts_extracted());
    let current = FactDerivationAdapter::typed_work_key(&f.estate_id, &drawer);
    let store = DerivationStore::new(Arc::clone(&f.storage));
    assert_eq!(store.accepted(&current).unwrap().expect("accepted under the current revision").outcome, DerivationOutcome::CompleteEmpty);
    // The state a pre-2S21j Rust build left: its pointer under the retired revision only.
    f.storage.row_store().delete("derivation_acceptance", &persistence_kit::StoragePredicate::Eq(
        persistence_kit::Column::new("derivation_acceptance", "work_key_digest"), TypedValue::Text(current.digest().unwrap()))).unwrap();
    accept_typed(&f, &id, "A friendly hello.", &retired_typed_target_policy_revision());
    assert!(store.accepted(&current).unwrap().is_none());

    let report = rederive_retired_typed_fact_results(Arc::clone(&f.storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission())).unwrap();
    assert_eq!(report.marked, 1);
    assert!(!f.store.get_drawer(&id).unwrap().unwrap().are_facts_extracted());
    let second = f.coordinator.run_fact_extraction_batch(&f.handle, 16, NOW + 1_000).unwrap();
    assert_eq!(second.completed_sources, 1, "the duty restarts the completed checkpoint and re-derives");
    assert!(f.store.get_drawer(&id).unwrap().unwrap().are_facts_extracted());
    assert_eq!(store.accepted(&current).unwrap().expect("re-derived under the current revision").outcome, DerivationOutcome::CompleteEmpty);
    let again = rederive_retired_typed_fact_results(Arc::clone(&f.storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission())).unwrap();
    assert_eq!((again.marked, again.current), (0, 1));
}
