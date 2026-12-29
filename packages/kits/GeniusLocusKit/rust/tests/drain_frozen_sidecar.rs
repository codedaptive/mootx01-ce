// codechi:test rit
use genius_locus_kit::{EstateCoordinator, EstateHandle, EstateMountState};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::Storage;
use std::sync::Arc;
use substrate_types::Fingerprint256;
use synapsekit::VectorStore;
use uuid::Uuid;

const NOW_MS: i64 = 1_750_000_000_000;

fn open_stored() -> (EstateCoordinator, EstateHandle) {
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW_MS, None).unwrap());
    let mut coord = EstateCoordinator::new();
    let h = coord
        .open(store, OwnerCredentials::new("stored-owner"), 0, 100)
        .expect("open stored estate");
    (coord, h)
}

// A frozen stored estate needs an existing root node. Seed it through a normal
// open, then close and reopen the same store with the frozen policy.
fn open_stored_frozen() -> (EstateCoordinator, EstateHandle) {
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW_MS, None).unwrap());
    let mut coord = EstateCoordinator::new();
    let seeded = coord
        .open(Arc::clone(&store), OwnerCredentials::new("stored-owner"), 0, 100)
        .expect("seed open");
    coord.close(&seeded).expect("close seed");
    let h = coord
        .open_with_policy(store, OwnerCredentials::new("stored-owner"), 0, 100, false, true)
        .expect("frozen reopen");
    (coord, h)
}

// Unique sidecar paths isolate parallel tests; cleanup also runs on assertion failure.
struct SidecarFile(std::path::PathBuf);

impl Drop for SidecarFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

// add_vector marks the resident array dirty without flushing the sidecar. Read
// the counter after setup, since the store's first use can itself write a sidecar.
fn dirty_sidecar_store() -> (Arc<VectorStore>, SidecarFile) {
    let path = std::env::temp_dir().join(format!("glk-drain-sidecar-{}.vec", Uuid::new_v4()));
    let guard = SidecarFile(path.clone());
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    storage.open(&VectorStore::schema_declaration()).expect("open vector schema");
    let vs = Arc::new(VectorStore::new(storage, Some(path)));
    vs.add_vector(
        "drain-item",
        &Fingerprint256::new(0xAAAA, 0xBBBB, 0xCCCC, 0xDDDD),
        "drain-model",
        "1",
        NOW_MS,
    )
    .expect("add_vector");
    (vs, guard)
}

#[test]
fn drain_frozen_stored_does_not_flush_sidecar() {
    let (mut coord, h) = open_stored_frozen();
    let (vs, _sidecar) = dirty_sidecar_store();
    coord.register_vector_store(&h, Arc::clone(&vs));
    let before = vs.sidecar_write_count();

    coord.drain(&h).expect("frozen drain");

    assert_eq!(coord.mount_state(&h), Some(EstateMountState::Quiesced));
    assert_eq!(
        vs.sidecar_write_count(),
        before,
        "frozen drain must not flush the dirty vector sidecar"
    );
}

#[test]
fn drain_unfrozen_stored_flushes_sidecar() {
    let (mut coord, h) = open_stored();
    let (vs, _sidecar) = dirty_sidecar_store();
    coord.register_vector_store(&h, Arc::clone(&vs));
    let before = vs.sidecar_write_count();

    coord.drain(&h).expect("unfrozen drain");

    assert_eq!(coord.mount_state(&h), Some(EstateMountState::Quiesced));
    assert!(
        vs.sidecar_write_count() > before,
        "unfrozen drain must flush the dirty vector sidecar"
    );
}
