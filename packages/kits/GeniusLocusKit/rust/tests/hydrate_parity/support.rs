// Shared setup for hydrate_parity: the fixed clock, the in-memory and SQLite
// storage builders, the estate opener and the capture frame.

use std::sync::Arc;

use genius_locus_kit::EstateCoordinator;
use locus_kit::{
    drawer_operational::CaptureChannel,
    drawer_store_inmemory::InMemoryDrawerStore,
    estate::Estate,
    estate_types::{LatticeAnchor, OwnerCredentials},
    frames::CaptureFrame,
};
use persistence_kit::{
    inmemory::InMemoryStorage,
    BackendConfiguration, EstateConfiguration, SqliteStorage,
};
use uuid::Uuid;

// Fixed epoch-MILLISECONDS timestamp for deterministic tests (the unit
// `open_hydrating` and the store's `now` take).
// Never call std::time inside a test — all time enters through `now`.
pub(super) const NOW: i64 = 1_750_000_000_000;

// MARK: - Helpers

/// Build a fresh Arc<InMemoryStorage> with a new estate UUID.
/// Not pre-opened with any schema — GLK lifecycle handles that.
pub(super) fn make_in_memory() -> Arc<InMemoryStorage> {
    Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()))
}

/// Build a SqliteStorage in its own scratch directory. Returns (storage,
/// guard); the test holds the guard, and the directory with the file's
/// WAL/SHM sidecars goes on scope exit, even on panic.
pub(super) fn make_sqlite() -> (SqliteStorage, crate::scratch::ScratchDir) {
    let scratch = crate::scratch::ScratchDir::new("hydrate-parity");
    let path = scratch.join("estate.sqlite");
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.to_string_lossy().into_owned(),
            busy_timeout_secs: 5.0,
        },
    );
    let storage = SqliteStorage::new(config).expect("open sqlite for hydrate parity test");
    (storage, scratch)
}

/// Open a LocusKit estate directly on `storage` and register it in a
/// fresh `EstateCoordinator`. Returns (coordinator, handle).
///
/// Uses `open_estate_directly` (the hydration path's registration method)
/// so the estate is backed by the given storage without a second schema open.
pub(super) fn open_estate_on_storage(
    storage: Arc<InMemoryStorage>,
    owner: OwnerCredentials,
) -> (EstateCoordinator, genius_locus_kit::EstateHandle) {
    // Retain the backing storage before it is moved into the DrawerStore, so it
    // can be registered in storages[handle] (parity with coord.open).
    let storage_handle: Arc<dyn persistence_kit::Storage> = storage.clone();
    let store = Arc::new(
        InMemoryDrawerStore::with_storage(storage, NOW, None)
            .expect("InMemoryDrawerStore::with_storage"),
    );
    let estate = Estate::open(store, owner).expect("Estate::open");
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open_estate_directly(estate, storage_handle, 0, i64::MAX)
        .expect("open_estate_directly");
    (coord, handle)
}

/// Build a CaptureFrame using locus_kit types throughout.
pub(super) fn make_capture_frame(content: &str) -> CaptureFrame {
    CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "hydrate-rt",
        // "000" is the canonical unclassified sentinel (UDC root). The
        // capture_with_mode seam classifies non-empty content on the way in.
        LatticeAnchor::udc("000"),
        "hydrate-test",
        "test-model-v1",
    )
}
