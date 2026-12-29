// A failed coordinator open over a real estate store: the EstateOpenFailed
// detail is the source error's Display text.
use genius_locus_kit::coordinator::GeniusLocusKitError as E;

#[test]
fn coordinator_open_failure_detail_uses_source_display() {
    use std::sync::Arc;
    use genius_locus_kit::EstateCoordinator;
    use locus_kit::{drawer_store::DrawerStore, drawer_store_inmemory::InMemoryDrawerStore, estate_types::OwnerCredentials};

    let store = Arc::new(InMemoryDrawerStore::new(1_800_000_000_000, None).unwrap());
    store.set_meta("bitmap_layout_version", "v9.9").unwrap();
    let result = EstateCoordinator::new().open(store, OwnerCredentials::new("owner"), 0, 100);
    match result {
        Err(E::EstateOpenFailed { detail }) => assert_eq!(
            detail,
            "ManifestMismatch: key='bitmap_layout_version' found='v9.9' expected='v1.0'"
        ),
        other => panic!("expected EstateOpenFailed, got {other:?}"),
    }
}
