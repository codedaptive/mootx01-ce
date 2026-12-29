// codechi:test rit
// A read-preserving open of an estate with no active encoder row keeps the
// lane off and never seeds the registry.

use std::sync::{Arc, Mutex};

use corpus_kit_providers::EncoderModelSeed;
use genius_locus_kit::{DrainStatus, EstateCoordinator};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::encoder_model_store::EncoderModelStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::storage::Storage;
use uuid::Uuid;

use super::support::{lane, requested_since, SpyResolver, NOW};

/// A read-preserving open (`wire_glk_substores_readonly`, which activates
/// through `apply_existing_provisioned_embedding_provider`) of an estate
/// whose active row is switched off: no model requested, no encoder, the
/// registry still holds no active row, and both lanes read the lane off.
/// Twin of Swift `EncoderLaneOffTests.frozenOpenWithNoActiveRowKeepsTheLaneOff`.
#[test]
fn read_preserving_open_with_no_active_row_keeps_the_lane_off() {
    use corpus_kit_providers::default_ensemble;
    use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};

    let calls = Arc::new(Mutex::new(Vec::<String>::new()));
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let drawer_store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::with_storage(Arc::clone(&storage), NOW, None).unwrap());
    let storage: Arc<dyn Storage> = storage;
    let mut coord = EstateCoordinator::new();
    coord.set_model_directory_resolver(Box::new(SpyResolver(Arc::clone(&calls))));
    let handle = coord
        .open(drawer_store, OwnerCredentials::new("encoder-frozen-lane-off"), 0, i64::MAX)
        .expect("open");
    coord
        .provision_embedding_provider(&handle, EstateCoordinator::ENCODER_PROVIDER_ID)
        .expect("provider");
    // A writable wire first (the estate's earlier serve): it seeds the
    // bundled row. Then the row is switched off.
    let backing: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    EstateFormatStore::new(Arc::clone(&backing))
        .stamp(EstateFormatVersion::CURRENT, NOW)
        .expect("current format");
    coord
        .wire_glk_substores(&handle, Arc::clone(&backing), default_ensemble(), NOW)
        .expect("writable wire");
    let registry = EncoderModelStore::new(Arc::clone(&storage));
    assert_eq!(
        registry.active().unwrap().map(|row| row.model_id).as_deref(),
        Some(EncoderModelSeed::MODEL_ID)
    );
    registry.upsert(&EstateCoordinator::default_encoder_model_row(false)).unwrap();
    assert!(registry.active().unwrap().is_none());
    let requested_before = calls.lock().unwrap().len();

    coord
        .wire_glk_substores_readonly(&handle, backing, default_ensemble(), NOW + 1_000)
        .expect("read-preserving wire");

    let requested = requested_since(&calls, requested_before);
    assert!(requested.is_empty(), "a read-preserving open with no active row requests no model, got {requested:?}");
    assert!(coord.registered_span_encoder(&handle).is_none());
    assert!(registry.active().unwrap().is_none(), "a read-preserving open never seeds");
    assert_eq!(
        lane(&coord, &handle, DrainStatus::SPAN_ENCODE_NAME).detail.as_deref(),
        Some("encoder off: no active encoder recorded")
    );
    assert_eq!(
        lane(&coord, &handle, DrainStatus::FACT_VECTORS_NAME).detail.as_deref(),
        Some("encoder off: no active encoder recorded")
    );
    coord.close(&handle).expect("close");
}
