// codechi:test rit
// A provisioned estate whose bundled row is switched off keeps the lane off
// until the row is seeded again, then pays its debt under the recorded id.
// Past 150 lines: one test that walks the lane from off to paid.

use std::sync::{Arc, Mutex};

use corpus_kit::corpus::EmbeddingModelConfig;
use corpus_kit::encoder::EncoderModelSpec;
use corpus_kit_providers::EncoderModelSeed;
use genius_locus_kit::{
    DrainStatus, EstateCoordinator, EstateKind, EstateLifetime, EstateProvisionParams, SyncMode,
};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::encoder_model_store::EncoderModelStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::storage::Storage;
use uuid::Uuid;

use super::support::{
    lane, requested_since, span_rows, RecordedRowStubEncoder, SpyResolver, NOW,
};

#[test]
fn no_active_encoder_row_keeps_the_lane_off() {
    let calls = Arc::new(Mutex::new(Vec::<String>::new()));
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let new_database = crate::new_database::new_database(storage.as_ref());
    let drawer_store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::with_storage(Arc::clone(&storage), NOW, None).unwrap());
    let storage: Arc<dyn Storage> = storage;
    let mut coord = EstateCoordinator::new();
    coord.set_model_directory_resolver(Box::new(SpyResolver(Arc::clone(&calls))));

    // 1. Provision with provider "encoder": the open seeds the bundled row.
    let handle = coord
        .provision(
            new_database,
            drawer_store,
            Arc::clone(&storage),
            None,
            OwnerCredentials::new("encoder-lane-off"),
            EstateProvisionParams {
                estate_name: "EncoderLaneOffEstate".to_string(),
                kind: EstateKind::Glk,
                zoom_window_low: 1,
                zoom_window_high: 10,
                framework_profile: "KnowledgeWork".to_string(),
                sync_mode: SyncMode::None,
                lifetime: EstateLifetime::Durable,
            },
            vec![EmbeddingModelConfig::Deterministic],
        )
        .expect("provision GLK estate");
    assert_eq!(
        coord.provisioned_embedding_provider(&handle).unwrap().as_deref(),
        Some(EstateCoordinator::ENCODER_PROVIDER_ID)
    );
    let registry = EncoderModelStore::new(Arc::clone(&storage));
    assert_eq!(
        registry.active().unwrap().map(|row| row.model_id).as_deref(),
        Some(EncoderModelSeed::MODEL_ID)
    );

    // 2. Deactivate it: the registry now records no active encoder.
    registry.upsert(&EstateCoordinator::default_encoder_model_row(false)).unwrap();
    assert!(registry.active().unwrap().is_none());
    let requested_before = calls.lock().unwrap().len();

    // 3. Capture a drawer, file a fact, run the duty cycle and the fact pass.
    let frame = CaptureFrame::new(
        "encoder lane off drawer content",
        CaptureChannel::Typed,
        "encoder-lane-off",
        LatticeAnchor::udc("000"),
        "encoder-lane-off",
        "test-v1",
    );
    let drawer = coord.capture(&handle, frame, NOW).expect("capture");
    coord
        .add_kg_fact_with_id_and_origin(
            &handle,
            "fact-lane-off",
            "alpha project",
            "is owned by",
            "the beta team",
            "",
            &locus_kit::kg_fact::KGFactOrigin::default(),
            NOW,
        )
        .expect("file fact");
    coord.run_span_encode_batch(&handle, NOW).expect("duty batch");
    assert_eq!(coord.encode_owed_fact_vectors(&handle, NOW).expect("fact pass"), 0);

    // 4. Lane off: nothing requested, nothing registered, nothing written.
    let requested = requested_since(&calls, requested_before);
    assert!(
        requested.is_empty(),
        "a lane off with no active encoder recorded requests no model, got {requested:?}"
    );
    assert!(coord.registered_span_encoder(&handle).is_none());
    let store = coord.vector_store_for(&handle).expect("vector store");
    for model in [EncoderModelSpec::floor().model_id.as_str(), EncoderModelSeed::MODEL_ID] {
        assert!(span_rows(&store, &drawer.id, model).is_empty(), "drawer rows under {model}");
        assert!(span_rows(&store, "fact-lane-off", model).is_empty(), "fact rows under {model}");
    }
    let estate = coord.estate_for(&handle).unwrap();
    assert!(estate.count_span_index_debt().unwrap() > 0, "the drawer still owes its span rows");
    assert!(estate.count_fact_vector_debt().unwrap() > 0, "the fact still owes its two vectors");
    assert_eq!(
        lane(&coord, &handle, DrainStatus::SPAN_ENCODE_NAME).detail.as_deref(),
        Some("encoder off: no active encoder recorded")
    );
    assert_eq!(
        lane(&coord, &handle, DrainStatus::FACT_VECTORS_NAME).detail.as_deref(),
        Some("encoder off: no active encoder recorded")
    );
    assert!(registry.active().unwrap().is_none(), "a lane off never seeds the registry");

    // 5. Record the bundled encoder: the public activation entry requests exactly it.
    assert!(coord.seed_default_encoder_model_if_absent(&handle).unwrap());
    coord.activate_span_encoder_if_provisioned(&handle, false).expect("activate");
    assert_eq!(requested_since(&calls, requested_before), vec![EncoderModelSeed::MODEL_ID.to_string()]);
    assert_eq!(
        lane(&coord, &handle, DrainStatus::SPAN_ENCODE_NAME).detail.as_deref(),
        Some("encoder not loaded")
    );

    // The spy has no model directory, so no encoder loads. Register a stub
    // carrying the recorded row's spec (what a successful load of that row
    // registers) and let the duty pay the debt under the recorded id.
    coord.register_span_encoder(&handle, Arc::new(RecordedRowStubEncoder::new()));
    // The provision seeds hint drawers that owe spans too; a batch is
    // `encoder_batch` drawers, so a few cycles clear the whole debt.
    let debt = |coord: &EstateCoordinator| {
        let estate = coord.estate_for(&handle).unwrap();
        estate.count_span_index_debt().unwrap() + estate.count_fact_vector_debt().unwrap()
    };
    let mut cycles = 0;
    while cycles < 8 && debt(&coord) > 0 {
        coord.run_span_encode_batch(&handle, NOW).expect("duty batch");
        cycles += 1;
    }
    let estate = coord.estate_for(&handle).unwrap();
    assert_eq!(estate.count_span_index_debt().unwrap(), 0);
    assert_eq!(estate.count_fact_vector_debt().unwrap(), 0);
    assert!(!span_rows(&store, &drawer.id, EncoderModelSeed::MODEL_ID).is_empty());
    assert_eq!(
        span_rows(&store, "fact-lane-off", EncoderModelSeed::MODEL_ID)
            .iter()
            .map(|r| r.index)
            .collect::<Vec<_>>(),
        vec![0, 1]
    );
    let floor = EncoderModelSpec::floor().model_id;
    assert!(span_rows(&store, &drawer.id, &floor).is_empty());
    assert!(span_rows(&store, "fact-lane-off", &floor).is_empty());
    assert_eq!(
        lane(&coord, &handle, DrainStatus::SPAN_ENCODE_NAME).detail,
        Some(format!("model: {}", EncoderModelSeed::MODEL_ID))
    );

    coord.close(&handle).expect("close");
}
