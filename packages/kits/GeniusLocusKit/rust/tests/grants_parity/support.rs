// Shared setup for the grants_parity pieces: the fixed clock and the coordinator openers.

use genius_locus_kit::EstateCoordinator;
use std::sync::Arc;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::estate_types::OwnerCredentials;

pub(super) const NOW: i64 = 1_700_000_000;
pub(super) const NOW_F64: f64 = 1_700_000_000.0;  // Apple reference date seconds

pub(super) fn open_coord() -> (EstateCoordinator, genius_locus_kit::EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord.open_with_federation(store, OwnerCredentials::new("owner"), 0, 100, true).expect("open");
    (coord, handle)
}

/// Open a two-estate coordinator. Returns (coord, source_handle,
/// requester_handle). The source has a matching InMemoryDrawerStore; the
/// requester is an empty estate used only as the identity.
pub(super) fn open_two_estate_coord() -> (
    EstateCoordinator,
    genius_locus_kit::EstateHandle,
    genius_locus_kit::EstateHandle,
) {
    use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
    use locus_kit::drawer_store::DrawerStore;
    use locus_kit::estate_types::OwnerCredentials;
    use std::sync::Arc;

    let mut coord = EstateCoordinator::new();
    let src_store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let req_store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let src = coord.open_with_federation(src_store, OwnerCredentials::new("source"), 0, 100, true).expect("open source");
    let req = coord.open(req_store, OwnerCredentials::new("requester"), 0, 100).expect("open requester");
    (coord, src, req)
}
