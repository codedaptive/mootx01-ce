// The reindex completion marker records its supplied millisecond instant.
use std::sync::Arc;

use genius_locus_kit::EstateCoordinator;
use locus_kit::{
    drawer_store::DrawerStore, drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::OwnerCredentials,
};

#[test]
fn append_reindex_complete_marker_records_millisecond_instant() {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(1_750_000_000_000, None).unwrap());
    let handle = coord
        .open(store, OwnerCredentials::new("owner"), 0, 100)
        .unwrap();

    coord
        .append_reindex_complete_marker(&handle, 7, "reindex-unit", 1_750_000_000_123)
        .unwrap();
    let events = coord.audit_events(&handle, None, 100).unwrap();
    let markers: Vec<_> = events
        .iter()
        .filter(|event| event.verb == "reindexComplete")
        .collect();
    assert_eq!(markers.len(), 1);
    assert_eq!(markers[0].hlc.physical_time, 1_750_000_000_123);
    assert_eq!(markers[0].reason.as_deref(), Some("session=reindex-unit rows=7"));
}
