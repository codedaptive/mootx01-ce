// codechi:test rit
//! The lane-off once-set (`encoder_lane_off_logged`) across an open handle.
use super::*;
use super::support::RegisteredSpanEncoder;

/// The lane-off once-set (`encoder_lane_off_logged`) holds a handle once
/// per open: two retries on an open handle whose active row is switched
/// off record it once, close clears it, and a retry that reaches the
/// closed handle (storage gone) does not record it again. In-crate
/// because the set is `pub(crate)`.
#[test]
fn encoder_lane_off_once_set_follows_the_open() {
    use locus_kit::encoder_model_store::EncoderModelStore;
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> =
        Arc::new(locus_kit::drawer_store_inmemory::InMemoryDrawerStore::new(super::support::NOW, None).unwrap());
    let handle = coord
        .open(store, OwnerCredentials::new("encoder-lane-off-once"), 0, i64::MAX)
        .expect("open");
    coord
        .provision_embedding_provider(&handle, EstateCoordinator::ENCODER_PROVIDER_ID)
        .expect("provider");
    // Record the bundled row, then switch it off.
    assert!(coord.seed_default_encoder_model_if_absent(&handle).expect("seed"));
    let storage = Arc::clone(coord.storages.get(&handle).expect("retained storage"));
    EncoderModelStore::new(storage)
        .upsert(&EstateCoordinator::default_encoder_model_row(false))
        .expect("switch the row off");
    assert!(coord.active_encoder_model_record(&handle).expect("read").is_none());
    assert!(!coord.encoder_lane_off_logged.borrow().contains(&handle));

    // Two retries on the open handle: recorded, and only once.
    coord.activate_span_encoder(&handle, false);
    coord.activate_span_encoder(&handle, false);
    assert_eq!(coord.encoder_lane_off_logged.borrow().iter().filter(|h| **h == handle).count(), 1);
    assert_eq!(coord.encoder_lane_off_logged.borrow().len(), 1);

    // Close clears it.
    coord.close(&handle).expect("close");
    assert!(!coord.encoder_lane_off_logged.borrow().contains(&handle));

    // A retry that reaches the closed handle (storage gone) must not
    // record it: the once-set would otherwise hold a handle past close.
    coord.activate_span_encoder(&handle, false);
    assert!(
        !coord.encoder_lane_off_logged.borrow().contains(&handle),
        "a handle whose storage is gone is never recorded in the lane-off set"
    );
}

/// An open handle whose active `encoder_models` record cannot be read is
/// recorded in the lane-off once-set, once, and close clears it. The
/// record is made unreadable by an active row missing its required
/// columns, so the read errors instead of answering none. In-crate
/// because the set is `pub(crate)`.
#[test]
fn encoder_lane_off_once_set_records_an_unreadable_registry() {
    use locus_kit::encoder_model_store::EncoderModelStore;
    use persistence_kit::types::TypedValue;
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> =
        Arc::new(locus_kit::drawer_store_inmemory::InMemoryDrawerStore::new(super::support::NOW, None).unwrap());
    let handle = coord
        .open(store, OwnerCredentials::new("encoder-lane-off-unreadable"), 0, i64::MAX)
        .expect("open");
    coord
        .provision_embedding_provider(&handle, EstateCoordinator::ENCODER_PROVIDER_ID)
        .expect("provider");
    let storage = Arc::clone(coord.storages.get(&handle).expect("retained storage"));
    let mut row = BTreeMap::new();
    row.insert("model_id".to_string(), TypedValue::Text("unreadable-encoder".to_string()));
    row.insert("is_active".to_string(), TypedValue::Int(1));
    storage.row_store().insert("encoder_models", row).expect("insert the unreadable row");
    assert!(EncoderModelStore::new(storage).active().is_err(), "the active record must not decode");
    assert!(coord.active_encoder_model_record(&handle).is_err());
    assert!(!coord.encoder_lane_off_logged.borrow().contains(&handle));

    // Two retries on the open handle: recorded, and only once.
    coord.activate_span_encoder(&handle, false);
    coord.activate_span_encoder(&handle, false);
    assert!(coord.registered_span_encoder(&handle).is_none());
    assert_eq!(coord.encoder_lane_off_logged.borrow().len(), 1);
    assert!(
        coord.encoder_lane_off_logged.borrow().contains(&handle),
        "an open handle's unreadable registry is recorded"
    );

    coord.close(&handle).expect("close");
    assert!(!coord.encoder_lane_off_logged.borrow().contains(&handle));
}

#[test]
fn encoder_lane_off_once_set_records_recall_missing_model_directory() {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> =
        Arc::new(locus_kit::drawer_store_inmemory::InMemoryDrawerStore::new(super::support::NOW, None).unwrap());
    let handle = coord
        .open(store, OwnerCredentials::new("encoder-lane-off-recall-no-dir"), 0, i64::MAX)
        .expect("open");
    coord
        .provision_embedding_provider(&handle, EstateCoordinator::ENCODER_PROVIDER_ID)
        .expect("provider");
    assert!(coord.seed_default_encoder_model_if_absent(&handle).expect("seed"));

    coord.activate_span_encoder(&handle, false);
    coord.activate_span_encoder(&handle, false);
    assert!(coord.encoder_lane_off_logged.borrow().contains(&handle));
    assert_eq!(coord.encoder_lane_off_logged.borrow().len(), 1);
    assert!(coord.registered_span_encoder(&handle).is_none());

    coord.close(&handle).expect("close");
    assert!(!coord.encoder_lane_off_logged.borrow().contains(&handle));
}

#[test]
fn encoder_lane_off_once_set_records_bulk_missing_model_directory() {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> =
        Arc::new(locus_kit::drawer_store_inmemory::InMemoryDrawerStore::new(super::support::NOW, None).unwrap());
    let handle = coord
        .open(store, OwnerCredentials::new("encoder-lane-off-bulk-no-dir"), 0, i64::MAX)
        .expect("open");
    coord.set_encoder_compute_units(crate::encoder_compute_units::EncoderComputeUnits {
        compute: corpus_kit::encoder::PlacementUnit::NeuralEngine,
        bulk: corpus_kit::encoder::PlacementUnit::Gpu,
    });
    coord.register_span_encoder(
        &handle,
        Arc::new(RegisteredSpanEncoder(corpus_kit::encoder::EncoderModelSpec::floor())),
    );

    assert!(coord
        .span_encoder_for_lane(&handle, crate::encoder_compute_units::EncoderLane::Bulk, 0)
        .is_none());
    assert!(coord
        .span_encoder_for_lane(&handle, crate::encoder_compute_units::EncoderLane::Bulk, 0)
        .is_none());
    assert!(coord.encoder_lane_off_logged.borrow().contains(&handle));
    assert_eq!(coord.encoder_lane_off_logged.borrow().len(), 1);

    coord.close(&handle).expect("close");
    assert!(!coord.encoder_lane_off_logged.borrow().contains(&handle));
}
