// codechi:test rit
//! A cancelled fact batch stops before its next model wave.
//! The batch prefetches stage by stage (every source's finder pass, then
//! every Tiny generation, then every judge score); cancelling it during the
//! finder wave leaves the next source's finder pass and the whole Tiny wave
//! uncalled, and the batch returns `GeniusLocusKitError::Cancelled`. Swift
//! twin: `FactBatchCancellationTests`.
use std::{
    path::Path,
    sync::{atomic::{AtomicUsize, Ordering}, Arc, Mutex},
};

use fact_extraction_kit::*;
use fact_extraction_kit_providers::SelectedTinyFactExtractor;
use genius_locus_kit::{derivations::DerivationStore, EstateCoordinator, GeniusLocusKitError};
use locus_kit::{
    adjectives::AdjectiveSensitivity, drawer_operational::CaptureChannel, drawer_store::DrawerStore,
    drawer_store_inmemory::InMemoryDrawerStore, estate_types::{LatticeAnchor, OwnerCredentials},
    fact_derivation_binding::FactDerivationBindingStore, fact_enumeration::FactCanonicalValueStore,
    frames::CaptureFrame,
};

const NOW: i64 = 1_800_000_000_000;

/// One span per source, routed to `residence`. Its first finder call cancels
/// the batch, standing in for a host that cancels mid-wave.
struct CancellingSelector {
    finds: Arc<AtomicUsize>,
    cancellation: Arc<Mutex<Option<FactBatchCancellation>>>,
}
impl FactSpanListSelector for CancellingSelector {
    fn split(&self, text: &str, _: usize) -> Result<Vec<FactTemplateSourceSpan>, FactExtractionError> {
        Ok(vec![FactTemplateSourceSpan { text: text.into(), start_scalar: 0, end_scalar: text.chars().count() }])
    }
    fn find(&self, _: &str) -> Result<Vec<FactTemplateFinding>, FactExtractionError> {
        self.finds.fetch_add(1, Ordering::SeqCst);
        if let Some(cancellation) = self.cancellation.lock().unwrap().as_ref() { cancellation.cancel(); }
        Ok(vec![FactTemplateFinding { template: "residence".into(), variant: None, confidence: 1.0 }])
    }
}

#[test]
fn a_cancelled_batch_stops_before_its_next_model_wave() {
    let mut coordinator = EstateCoordinator::new();
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).expect("store"));
    let handle = coordinator
        .open(Arc::clone(&store) as Arc<dyn DrawerStore>, OwnerCredentials::new("fact-batch-cancellation"), 0, 100)
        .expect("open estate");
    let storage = DrawerStore::storage(store.as_ref()).expect("storage");
    genius_locus_kit::hydration::open_estate_layout(storage.as_ref()).expect("estate layout");
    storage.open(&DerivationStore::schema_declaration()).expect("derivation schema");
    storage.open(&FactDerivationBindingStore::schema_declaration()).expect("binding schema");
    storage.open(&FactCanonicalValueStore::schema_declaration()).expect("canonical fact schema");

    let conformance = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../FactExtractionKit/Tests/Conformance");
    let library = FactTemplateLibrary::load(&conformance.join("template_projection_v2_templates"), "cancellation".into())
        .expect("the conformance library loads");
    let finds = Arc::new(AtomicUsize::new(0));
    let generations = Arc::new(AtomicUsize::new(0));
    let cancellation = Arc::new(Mutex::new(None));
    let counted = Arc::clone(&generations);
    let extractor = SelectedTinyFactExtractor::new(
        FactExtractorModelSpec {
            provider_id: "test".into(),
            model_id: "tiny".into(),
            model_version: "1".into(),
            schema_version: "cancellation-v1".into(),
            extractor_kind: FactExtractorKind::SpecializedModel,
            maximum_input_characters: 100_000,
            maximum_facts_per_source: 64,
        },
        None,
        library,
        Arc::new(CancellingSelector { finds: Arc::clone(&finds), cancellation: Arc::clone(&cancellation) }),
        Arc::new(move |_: &str, _: &FactWorkBudget| {
            counted.fetch_add(1, Ordering::SeqCst);
            Ok("{\"residence\": []}".to_string())
        }),
    );
    coordinator.activate_fact_extractor(Arc::new(extractor), "cancellation-v1", &handle).expect("activate");
    coordinator.permit_fact_extraction_for_testing(&handle, NOW).expect("permit fact extraction");
    // The fixture sources go straight to the estate rather than through the
    // coordinator's capture verb. The verb also writes each drawer's SSC facts,
    // and the first of those anchors a noun through `eidetic_lib::lookup`, which
    // loads the bundled FDC artifacts: about 10 s in a debug build, paid once
    // per process by whichever test captures first. Cancellation reads neither
    // the facts nor the wing lexicon the verb folds, so the sources need only
    // exist.
    for text in ["Maya lives in Lisbon.", "Olga lives in Porto."] {
        let mut frame = CaptureFrame::new(text, CaptureChannel::Typed, "cancellation", LatticeAnchor::udc("004"),
            "fixture", "fixture-v1");
        frame.sensitivity = AdjectiveSensitivity::Normal;
        coordinator.estate_for(&handle).expect("estate").capture(frame, NOW).expect("capture source");
    }

    let work = coordinator.prepare_fact_extraction_batch(&handle, 2, NOW).expect("prepare").expect("a batch is owed");
    *cancellation.lock().unwrap() = Some(work.cancellation());
    let outcome = work.run();

    assert!(matches!(outcome, Err(GeniusLocusKitError::Cancelled)), "{outcome:?}");
    assert_eq!(finds.load(Ordering::SeqCst), 1, "the second source's finder pass never runs");
    assert_eq!(generations.load(Ordering::SeqCst), 0, "the Tiny wave never runs");
}
