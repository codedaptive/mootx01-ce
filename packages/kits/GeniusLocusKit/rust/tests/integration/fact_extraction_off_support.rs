use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};
use fact_extraction_kit::{FactExtractionError, FactExtractionRequest, FactExtractionResponse,
    FactExtractor, FactExtractorKind, FactExtractorModelSpec};
use genius_locus_kit::{brain::duty_queue::DutyKind, EstateCoordinator, EstateHandle};
use locus_kit::{drawer_operational::CaptureChannel, drawer_store::DrawerStore,
    drawer_store_inmemory::InMemoryDrawerStore, estate_types::{LatticeAnchor, OwnerCredentials}, frames::CaptureFrame};

pub const NOW: i64 = 1_700_000_000_000;

pub struct CountingExtractor { pub calls: Arc<AtomicUsize>, spec: FactExtractorModelSpec }
impl CountingExtractor {
    pub fn new(calls: Arc<AtomicUsize>) -> Self {
        Self { calls, spec: FactExtractorModelSpec { provider_id: "fact-off".into(), model_id: "fact-off".into(),
            model_version: "1".into(), schema_version: "kgfact-extraction-v1".into(),
            extractor_kind: FactExtractorKind::SpecializedModel, maximum_input_characters: 16_384,
            maximum_facts_per_source: 8 } }
    }
}
impl FactExtractor for CountingExtractor {
    fn spec(&self) -> &FactExtractorModelSpec { &self.spec }
    fn extract(&self, request: &FactExtractionRequest) -> Result<FactExtractionResponse, FactExtractionError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Ok(FactExtractionResponse { source_digest: request.source_digest.clone(), provider_id: self.spec.provider_id.clone(),
            model_id: self.spec.model_id.clone(), model_version: self.spec.model_version.clone(),
            schema_version: self.spec.schema_version.clone(), candidates: vec![] })
    }
}

pub fn estate() -> (EstateCoordinator, EstateHandle, Arc<InMemoryDrawerStore>) {
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let mut kit = EstateCoordinator::new();
    let handle = kit.open(Arc::clone(&store) as Arc<dyn DrawerStore>, OwnerCredentials::new("fact-off"), 0, 100).unwrap();
    let storage = store.storage().unwrap();
    genius_locus_kit::hydration::open_estate_layout(storage.as_ref()).unwrap();
    storage.open(&genius_locus_kit::derivations::DerivationStore::schema_declaration()).unwrap();
    storage.open(&genius_locus_kit::preferred_worker::PreferredWorkerStore::schema_declaration()).unwrap();
    storage.open(&locus_kit::fact_derivation_binding::FactDerivationBindingStore::schema_declaration()).unwrap();
    (kit, handle, store)
}

pub fn capture(kit: &mut EstateCoordinator, handle: &EstateHandle) -> String {
    kit.capture(handle, CaptureFrame::new("A circuit analysis note.", CaptureChannel::Typed, "fact-off",
        LatticeAnchor::udc("500"), "test", "test-v1"), NOW).unwrap().id
}

pub fn assert_extraction_off(kit: &mut EstateCoordinator, handle: &EstateHandle, store: &dyn DrawerStore) {
    capture(kit, handle);
    let calls = Arc::new(AtomicUsize::new(0));
    kit.activate_fact_extractor(Arc::new(CountingExtractor::new(Arc::clone(&calls))), "fact-off", handle).unwrap();
    let facts = store.all_kg_facts().unwrap().len();
    let status = kit.fact_extraction_work_status(handle, NOW).unwrap();
    assert_eq!(status.disabled, 1);
    assert_eq!(status.runnable, 0);
    assert_eq!(status.worker_reason.as_deref(), Some("featureDisabled"));
    assert_eq!(kit.duty_debt_at(handle, DutyKind::FactExtraction, NOW).unwrap(), 0);
    assert!(kit.prepare_fact_extraction_batch(handle, 16, NOW).unwrap().is_none());
    let _ = kit.enqueue_duty(handle, DutyKind::FactExtraction, NOW).unwrap();
    assert_eq!(kit.drain_duty(handle, DutyKind::FactExtraction, NOW).unwrap().units_paid, 0);
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    assert_eq!(store.all_kg_facts().unwrap().len(), facts);
}
