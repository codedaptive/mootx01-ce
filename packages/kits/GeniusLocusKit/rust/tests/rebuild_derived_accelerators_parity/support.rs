// Shared setup for the rebuild-derived-accelerators tests: the fixture clock and
// the storage-backed and bare estate openers, plain and frozen.

use genius_locus_kit::{EstateCoordinator, EstateHandle};
use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::error::LocusKitError;
use locus_kit::estate_types::OwnerCredentials;
use std::sync::Arc;
use uuid::Uuid;

pub(super) const NOW_MS: i64 = 1_750_000_000_000;
const PARENT: &str = "00000000-0000-4000-8000-000000000001";

// A store that keeps the trait default `storage() -> None`, so `open` registers
// no storage for the estate and `rebuild_derived_accelerators` takes its bare
// in-memory branch. Its write methods keep the trait defaults, which fail loudly,
// so the drawers are filed on the inner store before it is wrapped. Only the reads
// that `open` and the bare branch call are forwarded: the manifest, the drawers,
// and the per-row audit trail (`Estate::audit_trail` goes through
// `audit_events_for_row`).
struct StorageLessDrawerStore(InMemoryDrawerStore);

impl DrawerStore for StorageLessDrawerStore {
    fn read_manifest(&self) -> Result<locus_kit::manifest::ManifestValues, LocusKitError> {
        self.0.read_manifest()
    }

    fn set_meta(&self, key: &str, value: &str) -> Result<(), LocusKitError> {
        self.0.set_meta(key, value)
    }

    fn all_drawers(&self) -> Result<Vec<Drawer>, LocusKitError> {
        self.0.all_drawers()
    }

    fn room_level_fingerprints(&self) -> Result<Vec<locus_kit::container_fingerprint_store::RoomLevelEntry>, LocusKitError> {
        self.0.room_level_fingerprints()
    }

    fn audit_events_for_row(&self, row_id: &str) -> Result<Vec<substrate_lib::verbs::AuditEvent>, LocusKitError> {
        self.0.audit_events_for_row(row_id)
    }
}

// An estate with a durable storage, so `rebuild_derived_accelerators` takes the
// storage-backed branch.
pub(super) fn open_stored() -> (EstateCoordinator, genius_locus_kit::EstateHandle) {
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW_MS, None).unwrap());
    let mut coord = EstateCoordinator::new();
    let h = coord
        .open(store, OwnerCredentials::new("stored-owner"), 0, 100)
        .expect("open stored estate");
    (coord, h)
}

// The same storage-backed estate, opened frozen. A frozen open refuses an estate
// with no root node, so the estate is first opened normally to seed the root,
// then closed and reopened through the public `open_with_policy` with `frozen`
// set. The handle is equal across the reopen (same estate UUID, same window).
pub(super) fn open_stored_frozen() -> (EstateCoordinator, EstateHandle) {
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

// The bare estate's store: three drawers filed on the inner store before it is
// wrapped, because the wrapper's write methods fail loudly.
fn bare_store() -> Arc<dyn DrawerStore> {
    let inner = InMemoryDrawerStore::new(NOW_MS, None).unwrap();
    for i in 0..3 {
        let mut drawer = Drawer::new(
            Uuid::new_v4().to_string(),
            format!("bare drawer body {i}"),
            PARENT,
            "bilby",
            NOW_MS,
            "test-v1",
        );
        drawer.udc_code = "001".to_string();
        inner.add_drawer(&drawer, NOW_MS).expect("file drawer on inner store");
    }
    Arc::new(StorageLessDrawerStore(inner))
}

// A bare estate (no storage) holding three drawers.
pub(super) fn open_bare() -> (EstateCoordinator, genius_locus_kit::EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let h = coord
        .open(bare_store(), OwnerCredentials::new("bare-owner"), 0, 100)
        .expect("open bare estate");
    (coord, h)
}

// The same bare estate, opened frozen. A bare frozen open needs no root node, so
// it opens directly through the public `open_with_policy` with `frozen` set.
pub(super) fn open_bare_frozen() -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let h = coord
        .open_with_policy(bare_store(), OwnerCredentials::new("bare-owner"), 0, 100, false, true)
        .expect("open frozen bare estate");
    (coord, h)
}
