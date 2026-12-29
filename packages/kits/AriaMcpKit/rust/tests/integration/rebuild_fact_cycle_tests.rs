// codechi:test rit
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use aria_mcp::estate_host::rebuild_fact_cycle;
use aria_mcp::estate_registry::EstateRegistry;
use aria_mcp::runtime::TypedFactExtractionCycle;
use fact_extraction_kit::contract::{
    FactExtractionError, FactExtractionRequest, FactExtractionResponse, FactExtractor,
    FactExtractorKind, FactExtractorModelSpec,
};
use genius_locus_kit::{EstatePreferenceKey, EstatePreferenceValue};

use crate::scratch::ScratchDir;

struct EarlierExtractor(FactExtractorModelSpec);

impl FactExtractor for EarlierExtractor {
    fn spec(&self) -> &FactExtractorModelSpec {
        &self.0
    }

    fn extract(&self, _: &FactExtractionRequest) -> Result<FactExtractionResponse, FactExtractionError> {
        Err(FactExtractionError::Unavailable("not used".into()))
    }
}

// Swift twin: FactExtractionWithoutPackageTests.rebuildWithoutExtractorDetachesEarlierOne.
#[test]
fn a_rebuild_that_finds_no_extractor_detaches_the_earlier_one() {
    let scratch = ScratchDir::new("aria-rebuild-no-extractor");
    std::fs::write(scratch.join("config.json"), r#"{"daemon":{}}"#).unwrap();
    let registry = EstateRegistry::new_inmemory();
    let (coord, handle) = (registry.coord, registry.default.handle);
    {
        let mut coordinator = coord.lock().unwrap();
        coordinator.provision_preference(
            &handle, EstatePreferenceKey::FactExtraction, EstatePreferenceValue::On, 0,
        ).unwrap();
        coordinator.activate_fact_extractor(Arc::new(EarlierExtractor(FactExtractorModelSpec {
            provider_id: "test".into(),
            model_id: "test".into(),
            model_version: "1".into(),
            schema_version: "1".into(),
            extractor_kind: FactExtractorKind::SpecializedModel,
            maximum_input_characters: 100,
            maximum_facts_per_source: 1,
        })), "earlier", &handle).unwrap();
        assert!(coordinator.registered_fact_extractor(&handle).is_some());
    }

    let counter = Arc::new(AtomicUsize::new(0));
    let calls = Arc::clone(&counter);
    let cycle: TypedFactExtractionCycle = Arc::new(move || {
        calls.fetch_add(1, Ordering::SeqCst);
        Ok(0)
    });
    let slot = Mutex::new(Some(cycle));

    assert!(rebuild_fact_cycle(&coord, handle, Some(scratch.path()), &slot, None).is_none());
    assert!(coord.lock().unwrap().registered_fact_extractor(&handle).is_none());
    assert!(slot.lock().unwrap().is_none());
    assert_eq!(counter.load(Ordering::SeqCst), 0);
}
