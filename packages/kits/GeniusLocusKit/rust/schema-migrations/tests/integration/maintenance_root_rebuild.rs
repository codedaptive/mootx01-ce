use std::sync::Arc;

use corpus_kit::corpus::EmbeddingModelConfig;
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::{EstateCoordinator, EstateHandle};
use genius_locus_kit_migrations::MigrationChainExt;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use persistence_kit::Storage;

const T0: i64 = 1_600_000_000_000;
const T3: i64 = 1_720_000_000_000;

fn pending_estate() -> (EstateCoordinator, EstateHandle, Arc<dyn Storage>) {
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(T0, None).unwrap());
    let storage = store.storage().unwrap();
    let mut coord = EstateCoordinator::new();
    let handle = coord.open(store, OwnerCredentials::new("rollup-recovery"), 0, i64::MAX).unwrap();
    let estate = coord.estate_for(&handle).unwrap();
    for (wing, room) in [("Science", "Lab"), ("Arts", "Studio")] {
        let mut frame = CaptureFrame::new(
            "seed drawer", CaptureChannel::Typed, room, LatticeAnchor::udc("001"),
            "rollup-recovery", "test-model",
        );
        frame.wing = Some(wing.to_owned());
        estate.capture(frame, T0).unwrap();
    }
    estate.set_meta("merkle_rollup_pending", "1").unwrap();
    EstateFormatStore::new(Arc::clone(&storage)).stamp(EstateFormatVersion::CURRENT, T0).unwrap();
    (coord, handle, storage)
}

#[test]
fn current_upgrade_and_online_open_leave_pending_roots_alone() {
    let (mut offline, offline_handle, _storage) = pending_estate();
    offline.upgrade_estate(&offline_handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), &crate::upgrade_queue::upgrade_queue(), T3, vec![corpus_kit::EmbeddingModelConfig::Deterministic]).unwrap();
    assert_eq!(offline.estate_for(&offline_handle).unwrap().meta("merkle_rollup_pending").unwrap().as_deref(), Some("1"));

    let (mut online, online_handle, _) = pending_estate();
    online.run_migration_chain(&online_handle, T3, vec![EmbeddingModelConfig::Deterministic]).unwrap();
    assert_eq!(online.estate_for(&online_handle).unwrap().meta("merkle_rollup_pending").unwrap().as_deref(), Some("1"));
}
